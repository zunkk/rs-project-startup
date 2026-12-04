use std::sync::LazyLock;

use chrono::{DateTime, Local, SecondsFormat, Utc};
use sidecar::version::Version;

static BUILD_TIME: LazyLock<String> = LazyLock::new(|| {
    let timestamp = option_env!("APP_BUILD_TIMESTAMP")
        .filter(|value| !value.is_empty())
        .unwrap_or("unknown");
    timestamp.parse::<DateTime<Utc>>().map_or_else(
        |_| timestamp.to_owned(),
        |datetime| {
            datetime
                .with_timezone(&Local)
                .to_rfc3339_opts(SecondsFormat::Secs, true)
        },
    )
});

pub(crate) static VERSION: LazyLock<Version> = LazyLock::new(|| Version {
    app_name: env!("CARGO_BIN_NAME"),
    app_desc: option_env!("CARGO_PKG_DESCRIPTION")
        .filter(|value| !value.is_empty())
        .unwrap_or(env!("CARGO_BIN_NAME")),
    app_authors: env!("CARGO_PKG_AUTHORS"),
    version: option_env!("APP_VERSION")
        .filter(|value| !value.is_empty())
        .unwrap_or(env!("CARGO_PKG_VERSION")),
    git_branch: git_value(option_env!("VERGEN_GIT_BRANCH")),
    git_commit: git_value(option_env!("VERGEN_GIT_SHA")),
    build_time: BUILD_TIME.as_str(),
});

pub(crate) static LONG_VERSION: LazyLock<String> = LazyLock::new(|| {
    let Version {
        version,
        git_branch,
        git_commit,
        build_time,
        ..
    } = *VERSION;
    format!(
        "{version}\ngit_branch：{git_branch}\ngit_commit：{git_commit}\nbuild_time：{build_time}"
    )
});

fn git_value(value: Option<&'static str>) -> &'static str {
    value
        .filter(|&value| !value.is_empty() && value != "VERGEN_IDEMPOTENT_OUTPUT")
        .unwrap_or("unknown")
}

#[cfg(test)]
mod tests {
    use clap::{Command, error::ErrorKind};

    use super::{LONG_VERSION, VERSION, git_value};

    #[test]
    fn clap_version_flags_have_distinct_output() {
        let version = *VERSION;
        let command = Command::new(version.app_name)
            .version(version.version)
            .long_version(LONG_VERSION.as_str());

        let short = command
            .clone()
            .try_get_matches_from([version.app_name, "-V"])
            .unwrap_err();
        assert_eq!(short.kind(), ErrorKind::DisplayVersion);
        assert_eq!(
            short.to_string(),
            format!("{} {}\n", version.app_name, version.version)
        );

        let long = command
            .try_get_matches_from([version.app_name, "--version"])
            .unwrap_err();
        assert_eq!(long.kind(), ErrorKind::DisplayVersion);
        assert_eq!(
            long.to_string(),
            format!(
                "{} {}\ngit_branch：{}\ngit_commit：{}\nbuild_time：{}\n",
                version.app_name,
                version.version,
                version.git_branch,
                version.git_commit,
                version.build_time,
            ),
        );
    }

    #[test]
    fn missing_git_metadata_is_unknown() {
        assert_eq!(git_value(None), "unknown");
        assert_eq!(git_value(Some("")), "unknown");
        assert_eq!(git_value(Some("VERGEN_IDEMPOTENT_OUTPUT")), "unknown");
    }
}
