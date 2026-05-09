use semver::Version;
use serde::Deserialize;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

pub fn check_update(current_version: &str) -> Option<String> {
    let url = "https://api.github.com/repos/syahrul-efendi/termitur/releases/latest";
    let agent = ureq::builder()
        .timeout(std::time::Duration::from_secs(3))
        .user_agent("termitur-updater")
        .build();

    let Ok(response) = agent.get(url).call() else {
        return None;
    };

    let Ok(release) = response.into_json::<Release>() else {
        return None;
    };

    let latest_tag = release.tag_name.trim_start_matches('v');
    
    let Ok(latest_ver) = Version::parse(latest_tag) else {
        return None;
    };
    
    let Ok(current_ver) = Version::parse(current_version) else {
        return None;
    };

    if latest_ver > current_ver {
        Some(release.tag_name)
    } else {
        None
    }
}
