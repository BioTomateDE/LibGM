use std::error::Error;
use std::fs::File;

const BASE: &str = "https://github.com/BioTomateDE/LibGM/releases/download/nightly";
const API: &str = "https://api.github.com/repos/BioTomateDE/LibGM/releases/tags/nightly";

pub const IS_GITHUB_BUILD: bool = option_env!("GITHUB_ACTIONS").is_some();

/// Returns true if a new exe was installed. It runs on the next start.
pub fn update() -> Result<bool, Box<dyn Error + Send + Sync>> {
    // Set by GitHub Actions at build time; local builds never update.
    if !IS_GITHUB_BUILD {
        return Ok(false);
    }

    let release: serde_json::Value = ureq::get(API).call()?.body_mut().read_json()?;
    let latest = release["name"].as_str().ok_or("release has no name")?;
    if latest == git_version::git_version!() {
        return Ok(false);
    }

    let new_exe = std::env::current_exe()?.with_added_extension("part");
    let mut response = ureq::get(format!("{BASE}/app.exe")).call()?;
    std::io::copy(&mut response.body_mut().as_reader(), &mut File::create(&new_exe)?)?;

    self_replace::self_replace(&new_exe)?;
    std::fs::remove_file(&new_exe)?;
    Ok(true)
}
