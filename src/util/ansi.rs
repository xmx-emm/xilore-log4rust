use crate::level::XilLogLevel;

pub const RESET: &str = "\x1B[0m";
const BOLD: &str = "\x1B[1m";
const FG_RED: &str = "\x1B[31m";
const FG_GREEN: &str = "\x1B[32m";
const FG_YELLOW: &str = "\x1B[33m";
const FG_BLUE: &str = "\x1B[34m";
const FG_CYAN: &str = "\x1B[36m";

pub fn colorize(level: XilLogLevel, text: &str) -> String {
    let prefix = match level {
        XilLogLevel::Trace => FG_CYAN,
        XilLogLevel::Debug => FG_BLUE,
        XilLogLevel::Info => FG_GREEN,
        XilLogLevel::Warn => FG_YELLOW,
        XilLogLevel::Error => FG_RED,
    };
    let prefix = if level == XilLogLevel::Error {
        format!("{prefix}{BOLD}")
    } else {
        prefix.to_string()
    };
    format!("{prefix}{text}{RESET}")
}

pub fn color_disabled_by_env() -> bool {
    if std::env::var_os("NO_COLOR").is_some() {
        return true;
    }
    if std::env::var("TERM")
        .map(|t| t.eq_ignore_ascii_case("dumb"))
        .unwrap_or(false)
    {
        return true;
    }
    if std::env::var("CI")
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
    {
        return true;
    }
    for key in [
        "GITHUB_ACTIONS",
        "GITLAB_CI",
        "JENKINS_URL",
        "TEAMCITY_VERSION",
        "BUILDKITE",
        "TRAVIS",
    ] {
        if std::env::var_os(key).is_some() {
            return true;
        }
    }
    false
}
