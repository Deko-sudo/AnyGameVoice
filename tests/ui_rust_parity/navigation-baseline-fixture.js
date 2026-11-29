// Historical navigation used exclusively for parity checks, never shipped with the app.
window.setTab = tab => {
  state.tab = tab;
  for (const name of ['dialogue', 'voices', 'jobs', 'research']) {
    document.getElementById(`${name}-panel`).hidden = name !== tab;
    const button = document.querySelector(`[data-tab="${name}"]`);
    button.classList.toggle('active', name === tab);
    if (name === tab) button.setAttribute('aria-current', 'page');
    else button.removeAttribute('aria-current');
  }
};
document.querySelectorAll('[data-tab]').forEach(button => button.addEventListener('click', () => setTab(button.dataset.tab)));
