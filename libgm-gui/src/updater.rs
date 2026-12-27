use std::env::consts::ARCH;
use std::fs::File;

use anyhow::Context;
use ureq::http::Response;

const API: &str = "https://api.github.com/repos/BioTomateDE/LibGM/releases/tags/nightly";
const BASE: &str = "https://github.com/BioTomateDE/LibGM/releases/download/nightly";

pub const IS_GITHUB_BUILD: bool = option_env!("GITHUB_ACTIONS").is_some();

/// Returns true if a new exe was installed. It runs on the next start.
pub fn update() -> anyhow::Result<bool> {
    // Set by GitHub Actions at build time; local builds never update.
    if !IS_GITHUB_BUILD {
        return Ok(false);
    }

    let agent: ureq::Agent =
        ureq::Agent::config_builder().http_status_as_error(false).build().into();

    let mut resp = send_request(API, &agent).context("failed to call github api")?;
    let release: serde_json::Value =
        resp.body_mut().read_json().context("failed to read json from response")?;
    let latest =
        release["name"].as_str().with_context(|| format!("release has no name: {release:?}"))?;
    if latest == crate::GIT_VERSION {
        return Ok(false);
    }

    let current_exe = std::env::current_exe().context("failed to get current exe")?;
    let new_exe = current_exe.with_added_extension("part");
    let url = format!("{BASE}/libgm-gui-windows-{ARCH}.exe");
    let mut response =
        send_request(&url, &agent).context("failed to make request to download the new version")?;
    let mut file = File::create(&new_exe).with_context(|| {
        format!("failed to create temporary download file {}", new_exe.display())
    })?;
    std::io::copy(&mut response.body_mut().as_reader(), &mut file)
        .context("failed to write response bytes to temporary download file")?;

    self_replace::self_replace(&new_exe).with_context(|| {
        format!(
            "failed to replace self exe `{}` with `{}`",
            current_exe.display(),
            new_exe.display(),
        )
    })?;
    std::fs::remove_file(&new_exe).with_context(|| {
        format!("failed to remove temporary download file {}", new_exe.display())
    })?;
    Ok(true)
}

pub fn restart() -> anyhow::Result<!> {
    let exe: std::path::PathBuf = std::env::current_exe().context("failed to get current exe")?;
    let child = std::process::Command::new(exe).spawn().context("failed to spawn self exe")?;
    _ = winsafe::AllowSetForegroundWindow(Some(child.id()));
    std::process::exit(0);
}

fn send_request(url: &str, agent: &ureq::Agent) -> anyhow::Result<Response<ureq::Body>> {
    log::debug!("Sending GET request to {url}");
    let mut resp =
        agent.get(url).call().with_context(|| format!("failed to send GET request to {url}"))?;
    let status = resp.status();
    if status.is_success() {
        return Ok(resp);
    }
    let text: String = resp.body_mut().read_to_string().with_context(|| {
        format!("failed to retrieve response body from failed request with status {status}")
    })?;
    Err(anyhow::anyhow!("request to {url} failed with status {status}: {text:?}"))
}
