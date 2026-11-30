"""Line-oriented browser transport for Rust-owned regression scenarios.

This process owns Playwright and its Chromium child. Fixtures, assertions,
scenario order and image comparisons are supplied by the Rust runner.
Only an isolated loopback studio is accepted; no real API is contacted.
"""

import json
import os
from pathlib import Path
import sys
from urllib.parse import urlsplit

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[2]


def locator(page, target):
    if isinstance(target, str):
        return page.locator(target)
    result = page.locator(target['selector'])
    if 'role' in target:
        result = result.get_by_role(target['role'], name=target['name'], exact=True)
    return result


def main():
    base = os.environ.get('AGV_UI_URL', '')
    url = urlsplit(base)
    if (url.scheme != 'http'
            or url.hostname not in ('127.0.0.1', 'localhost', '::1')
            or url.username or url.password):
        raise ValueError('AGV_UI_URL must be an isolated loopback studio.')
    base = f'{url.scheme}://{url.netloc}'
    with sync_playwright() as playwright:
        options = {'headless': True}
        if os.environ.get('AGV_CHROMIUM_EXECUTABLE'):
            options['executable_path'] = os.environ['AGV_CHROMIUM_EXECUTABLE']
        if os.environ.get('AGV_CHROMIUM_NO_SANDBOX') == '1':
            options['args'] = ['--no-sandbox']
        browser = playwright.chromium.launch(**options)
        context = page = None
        logs = {}
        try:
            for line in sys.stdin:
                try:
                    command = json.loads(line)
                    operation = command['op']
                    value = None
                    if operation == 'open':
                        if context:
                            context.close()
                        context = browser.new_context(viewport=command['viewport'], locale='ru-RU')
                        context.add_init_script("localStorage.setItem('agv-welcome-seen-v3','1')")
                        if command.get('theme'):
                            appearance = json.dumps({'theme': 'iris', 'mode': command['theme']})
                            context.add_init_script(
                                "localStorage.setItem('anygamevoice.appearance.v1', "
                                + json.dumps(appearance) + ")"
                            )
                        page = context.new_page()
                        if os.environ.get('AGV_TEST_CPU_THROTTLE'):
                            rate = float(os.environ['AGV_TEST_CPU_THROTTLE'])
                            if not 1 <= rate <= 10:
                                raise ValueError('CPU throttle must be between 1 and 10.')
                            context.new_cdp_session(page).send(
                                'Emulation.setCPUThrottlingRate', {'rate': rate},
                            )
                        logs = {
                            'page_errors': [], 'console_errors': [], 'http_errors': [],
                            'wasm_requests': 0, 'loader_patches': 0, 'dialogs': [],
                        }
                        page.on('pageerror', lambda error: logs['page_errors'].append(str(error)))
                        page.on('console', lambda message: (
                            logs['console_errors'].append(message.text)
                            if message.type == 'error' else None
                        ))
                        page.on('response', lambda response: (
                            logs['http_errors'].append(f'{response.status} {response.url}')
                            if response.status >= 400 else None
                        ))
                        fixture = command['fixture']
                        patch = command.get('patch')
                        # The factory keeps this page's configuration independent
                        # of subsequent messages read from the protocol stream.
                        context.route('**/*', make_router(
                            base, fixture, patch, command.get('baseline'),
                            command.get('abort_wasm', False), logs,
                        ))
                        page.goto(base, wait_until='load')
                        value = {'chromium': browser.version}
                    elif operation == 'eval':
                        value = page.evaluate(command['script'], command.get('arg'))
                    elif operation == 'wait':
                        page.wait_for_function(
                            command['script'], arg=command.get('arg'), timeout=20000,
                        )
                    elif operation == 'logs':
                        value = logs
                    elif operation == 'dialog':
                        accept = command['accept']

                        def handle(dialog):
                            logs['dialogs'].append(dialog.message)
                            dialog.accept() if accept else dialog.dismiss()

                        page.once('dialog', handle)
                    elif operation == 'reload':
                        page.reload(wait_until='load')
                    elif operation == 'key':
                        page.keyboard.press(command['key'])
                    elif operation == 'screenshot':
                        target = (locator(page, command['target'])
                                  if command.get('target') else page)
                        target.screenshot(path=command['path'], animations='disabled')
                    elif operation == 'file':
                        locator(page, command['target']).set_input_files({
                            'name': 'project.json', 'mimeType': 'application/json',
                            'buffer': json.dumps(command['data']).encode(),
                        })
                    elif operation == 'close':
                        if context:
                            context.close()
                            context = page = None
                    else:
                        target = locator(page, command['target'])
                        if operation == 'click':
                            target.click()
                        elif operation == 'focus':
                            target.focus()
                        elif operation == 'fill':
                            target.fill(command['value'])
                        elif operation == 'text':
                            value = target.inner_text()
                        elif operation == 'value':
                            value = target.input_value()
                        elif operation == 'count':
                            value = target.count()
                        elif operation == 'visible':
                            value = target.is_visible()
                        elif operation == 'disabled':
                            value = target.is_disabled()
                        elif operation == 'attribute':
                            value = target.get_attribute(command['name'])
                        elif operation == 'bounds':
                            value = target.bounding_box()
                        else:
                            raise ValueError('Unknown browser operation: ' + operation)
                    print(json.dumps({'ok': True, 'value': value}, ensure_ascii=False),
                          flush=True)
                except Exception as error:
                    print(json.dumps({'ok': False, 'error': str(error)}, ensure_ascii=False),
                          flush=True)
        finally:
            browser.close()


def make_router(base, fixture, patch, baseline, abort_wasm, logs):
    authority = urlsplit(base).netloc

    def route(request):
        address = urlsplit(request.request.url)
        if address.netloc != authority:
            request.abort()
            logs['http_errors'].append('External request blocked: ' + request.request.url)
            return
        path = address.path
        if '/api/studio/' in path:
            endpoint = path.split('/api/studio/', 1)[1]
            reply = next((body for prefix, body in fixture.items()
                          if endpoint.startswith(prefix)), {})
            request.fulfill(json=reply)
        elif path.endswith('baseline-fixture.js') and baseline:
            source = ROOT / 'tests/ui_rust_parity' / baseline
            request.fulfill(content_type='text/javascript', path=source)
        elif path.endswith('rust-ui-loader.js') and patch:
            response = request.fetch()
            source = response.text()
            if source.count(patch['from']) != 1:
                raise AssertionError('Expected exactly one historical-fixture insertion point.')
            logs['loader_patches'] += 1
            request.fulfill(response=response, body=source.replace(patch['from'], patch['to']))
        elif path.endswith('anygamevoice_ui_bg.wasm'):
            logs['wasm_requests'] += 1
            request.abort() if abort_wasm else request.continue_()
        else:
            request.continue_()

    return route


if __name__ == '__main__':
    main()
