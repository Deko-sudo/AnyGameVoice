use serde_json::{json, Value};
use std::{
    env, fs,
    io::{BufRead, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Browser {
    child: Child,
    input: Option<BufWriter<ChildStdin>>,
    output: BufReader<ChildStdout>,
    pub artifacts: PathBuf,
}

impl Browser {
    pub fn new(root: &Path, artifacts: PathBuf) -> Result<Self> {
        let python = env::var_os("AGV_TEST_PYTHON").unwrap_or_else(|| "python3".into());
        let mut child = Command::new(python)
            .arg("-B")
            .arg(root.join("tests/browser/rust_bridge.py"))
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let input = Some(BufWriter::new(
            child.stdin.take().ok_or("Missing bridge input")?,
        ));
        let output = BufReader::new(child.stdout.take().ok_or("Missing bridge output")?);
        Ok(Self {
            child,
            input,
            output,
            artifacts,
        })
    }
    pub fn call(&mut self, request: Value) -> Result<Value> {
        let input = self.input.as_mut().ok_or("Bridge is closed")?;
        serde_json::to_writer(&mut *input, &request)?;
        writeln!(input)?;
        input.flush()?;
        let mut line = String::new();
        if self.output.read_line(&mut line)? == 0 {
            return Err(format!("Browser transport exited during {}", request["op"]).into());
        }
        let response: Value = serde_json::from_str(&line)?;
        if response["ok"] != true {
            return Err(format!(
                "Browser operation {} failed: {}",
                request["op"], response["error"]
            )
            .into());
        }
        Ok(response["value"].clone())
    }
    pub fn eval(&mut self, script: &str) -> Result<Value> {
        self.call(json!({"op":"eval", "script":script}))
    }
    pub fn wait(&mut self, script: &str) -> Result<()> {
        self.call(json!({"op":"wait", "script":script}))?;
        Ok(())
    }
    pub fn action(&mut self, op: &str, target: impl Into<Value>) -> Result<()> {
        self.call(json!({"op":op, "target":target.into()}))?;
        Ok(())
    }
    pub fn value(&mut self, op: &str, target: &str) -> Result<Value> {
        self.call(json!({"op":op, "target":target}))
    }
    pub fn key(&mut self, key: &str) -> Result<()> {
        self.call(json!({"op":"key", "key":key}))?;
        Ok(())
    }
    pub fn choose(&mut self, id: &str, name: &str) -> Result<()> {
        self.action(
            "click",
            json!({"selector":format!("#{id}-menu"), "role":"option", "name":name}),
        )?;
        self.wait_for_closed_menus()
    }
    pub fn wait_for_closed_menus(&mut self) -> Result<()> {
        // Popover visibility changes synchronously, but its queued `toggle`
        // event updates aria-expanded later. Wait for both before inspecting it.
        self.wait(r#"() => !document.querySelector('.material-select-menu:popover-open') && !document.querySelector('.material-select-trigger[aria-expanded="true"]')"#)
    }
    pub fn close_menu(&mut self) -> Result<()> {
        self.key("Escape")?;
        self.wait_for_closed_menus()
    }
    pub fn menu(&mut self, id: &str) -> Result<()> {
        self.action("click", format!("#{id} + button"))?;
        self.wait(&format!(
            "() => document.getElementById({}).matches(':popover-open') && document.querySelector({}).getAttribute('aria-expanded') === 'true'",
            json!(format!("{id}-menu")), json!(format!("#{id} + button"))
        ))
    }
    pub fn screenshot(&mut self, target: Option<&str>, name: &str) -> Result<PathBuf> {
        let path = self.artifacts.join(name);
        self.call(json!({"op":"screenshot", "target":target, "path":path}))?;
        Ok(path)
    }
    pub fn errors(&mut self, include_network: bool) -> Result<()> {
        let logs = self.call(json!({"op":"logs"}))?;
        assert_eq!(logs["page_errors"], json!([]), "Unhandled browser error");
        if include_network {
            assert_eq!(logs["console_errors"], json!([]), "Console error");
            assert_eq!(logs["http_errors"], json!([]), "HTTP error");
        }
        Ok(())
    }
    pub fn open(
        &mut self,
        fixture: Value,
        width: u32,
        height: u32,
        theme: Option<&str>,
        baseline: Option<&str>,
        abort_wasm: bool,
    ) -> Result<()> {
        let patch = match baseline {
            Some("navigation-baseline-fixture.js") => {
                json!({"from":"await rust.boot_studio();", "to":"await rust.boot_studio(); rust.unmount_navigation(); await import('/assets/baseline-fixture.js');"})
            }
            Some("material-select-baseline.js") => {
                json!({"from":"await rust.default();", "to":"await rust.default(); rust.unmount_material_selects(); await import('/assets/baseline-fixture.js');"})
            }
            _ => Value::Null,
        };
        self.call(
            json!({"op":"open", "viewport":{"width":width,"height":height}, "theme":theme,
            "fixture":fixture, "baseline":baseline, "patch":patch, "abort_wasm":abort_wasm}),
        )?;
        Ok(())
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        self.input.take(); // EOF asks Python to close Chromium, including on assertion failure.
        let deadline = Instant::now() + Duration::from_secs(8);
        while Instant::now() < deadline {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            thread::sleep(Duration::from_millis(50));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn fixture(languages: Value) -> Value {
    json!({
        "health":{"status":"ok", "app":"AnyGameVoice"},
        "voices":{"voices":[], "engines":{"piper":true,"xtts":false,"silero":true,"bark":false}, "translation_languages":languages},
        "games":{"games":[], "libraries":[], "folder_shortcuts":[]},
        "models/plan":{"hardware":{"ram_gb":16,"available_ram_gb":8,"cpu_count":8,"gpu":"нет"},"research_class":"тест","upper_class":"тест","note":"","tts":[],"research":[],"searches":[]},
        "project/voice-blend":{"strength":0.95,"base_voice":"","protected_voices":[]},
        "cloud/rankings/russian":{"models":[],"published":"2026-01-01","state":"offline"}
    })
}

fn pixels(path: &Path) -> Result<(u32, u32, usize, Vec<u8>)> {
    let mut decoder = png::Decoder::new(BufReader::new(fs::File::open(path)?));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info()?;
    let mut bytes = vec![0; reader.output_buffer_size().ok_or("PNG is too large")?];
    let info = reader.next_frame(&mut bytes)?;
    bytes.truncate(info.buffer_size());
    let channels = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        _ => return Err("Expected RGB/RGBA screenshot".into()),
    };
    Ok((info.width, info.height, channels, bytes))
}

pub fn compare(left: &Path, right: &Path) -> Result<()> {
    if fs::read(left)? == fs::read(right)? {
        return Ok(());
    }
    let (width, height, channels, a) = pixels(left)?;
    let (other_width, other_height, other_channels, b) = pixels(right)?;
    if (width, height, channels) != (other_width, other_height, other_channels) {
        return Err(format!(
            "Screenshot dimensions differ: {} and {}",
            left.display(),
            right.display()
        )
        .into());
    }
    let mut changed = 0;
    for (a, b) in a.chunks_exact(channels).zip(b.chunks_exact(channels)) {
        let delta = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
        if delta != 0 {
            changed += 1;
        }
        if delta > 2 || changed > 4 {
            return Err(format!(
                "Screenshots differ: {} and {}; changed pixels={changed}, channel delta={delta}",
                left.display(),
                right.display()
            )
            .into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn png_comparison_rejects_real_differences_but_tolerates_bounded_rasterization() {
        let directory = env::temp_dir().join(format!("agv-png-test-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let write = |name: &str, width: u32, height: u32, data: &[u8]| {
            let path = directory.join(name);
            let mut encoder = png::Encoder::new(
                BufWriter::new(fs::File::create(&path).unwrap()),
                width,
                height,
            );
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder
                .add_text_chunk("fixture".into(), name.into())
                .unwrap();
            encoder
                .write_header()
                .unwrap()
                .write_image_data(data)
                .unwrap();
            path
        };
        let original = vec![128; 24];
        let baseline = write("baseline.png", 3, 2, &original);
        let identical = write("different-metadata.png", 3, 2, &original);
        assert_ne!(fs::read(&baseline).unwrap(), fs::read(&identical).unwrap());
        assert!(compare(&baseline, &identical).is_ok());
        let mut bounded = original.clone();
        for pixel in 0..4 {
            bounded[pixel * 4] += 2;
        }
        assert!(compare(&baseline, &write("bounded.png", 3, 2, &bounded)).is_ok());
        bounded[4 * 4] += 1;
        assert!(compare(&baseline, &write("too-many.png", 3, 2, &bounded)).is_err());
        let mut large_delta = original.clone();
        large_delta[3] += 3; // Include alpha, not only RGB.
        assert!(compare(&baseline, &write("delta.png", 3, 2, &large_delta)).is_err());
        assert!(compare(&baseline, &write("dimensions.png", 2, 3, &original)).is_err());
        fs::remove_dir_all(directory).unwrap();
    }
}
