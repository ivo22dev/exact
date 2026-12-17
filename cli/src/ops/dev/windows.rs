use std::{
    path::Path,
    process::{Child, Command, Stdio},
};

#[derive(Default)]
pub(super) struct Preview {
    child: Option<Child>,
    pub count: u64,
}
fn tool(name: &str) -> Command {
    let sibling = std::env::current_exe()
        .ok()
        .map(|p| p.with_file_name(format!("{name}{}", std::env::consts::EXE_SUFFIX)));
    Command::new(
        sibling
            .filter(|p| p.is_file())
            .unwrap_or_else(|| name.into()),
    )
}
impl Preview {
    pub fn active(&self) -> bool {
        self.child.is_some()
    }
    pub fn closed(&mut self) -> bool {
        if self
            .child
            .as_mut()
            .is_some_and(|c| matches!(c.try_wait(), Ok(Some(_))))
        {
            self.child = None;
            return true;
        }
        false
    }
    pub fn build(&mut self, app: &Path, launch: bool) -> Result<(), String> {
        if launch && !cfg!(windows) {
            return Err("Windows preview needs a Windows host".into());
        }
        let dir = app.join(".exact/dev-windows");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let plan = dir.join(format!(
            "preview-{}-{}.plan",
            std::process::id(),
            self.count % 2
        ));
        let output = tool("contract")
            .current_dir(app)
            .args(["build", "app.contract", "--target", "windows", "-o"])
            .arg(&plan)
            .stdout(Stdio::piped())
            .output()
            .map_err(|e| format!("contract: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "contract build: {} {}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        if launch {
            let next = tool("exact-windows")
                .current_dir(app)
                .arg(plan)
                .stdin(Stdio::null())
                .spawn()
                .map_err(|e| format!("exact-windows: {e}"))?;
            self.stop();
            self.child = Some(next);
        }
        self.count += 1;
        Ok(())
    }
    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
impl Drop for Preview {
    fn drop(&mut self) {
        self.stop();
    }
}
