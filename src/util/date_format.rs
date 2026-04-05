use chrono::{DateTime, Local, Utc};

/// Format timestamp (ms) using Java-style pattern subset or default.
pub fn format_timestamp_ms(ts_ms: i64, java_pattern: &str) -> String {
    let Some(dt) = DateTime::from_timestamp_millis(ts_ms) else {
        return String::new();
    };
    let dt = dt.with_timezone(&Local);
    let pat = java_pattern.trim();
    if pat.is_empty() || pat == "yyyy-MM-dd HH:mm:ss.SSS" {
        return format!(
            "{}.{:03}",
            dt.format("%Y-%m-%d %H:%M:%S"),
            dt.timestamp_subsec_millis()
        );
    }
    java_pattern_to_display(pat, &dt)
}

fn java_pattern_to_display(pat: &str, dt: &DateTime<Local>) -> String {
    // Minimal translation for common tokens used in xilore configs.
    let mut out = String::new();
    let mut chars = pat.chars().peekable();
    while let Some(c) = chars.next() {
        if c == 'y' {
            let mut n = 1usize;
            while chars.peek() == Some(&'y') {
                chars.next();
                n += 1;
            }
            if n >= 4 {
                use chrono::Datelike;
                out.push_str(&format!("{:04}", dt.year()));
            } else {
                use chrono::Datelike;
                out.push_str(&format!("{:02}", dt.year() % 100));
            }
        } else if c == 'M' {
            let mut n = 1usize;
            while chars.peek() == Some(&'M') {
                chars.next();
                n += 1;
            }
            use chrono::Datelike;
            if n >= 3 {
                out.push_str(&format!("{:02}", dt.month()));
            } else {
                out.push_str(&format!("{}", dt.month()));
            }
        } else if c == 'd' {
            let mut _n = 1usize;
            while chars.peek() == Some(&'d') {
                chars.next();
                _n += 1;
            }
            use chrono::Datelike;
            out.push_str(&format!("{:02}", dt.day()));
        } else if c == 'H' {
            let mut _n = 1usize;
            while chars.peek() == Some(&'H') {
                chars.next();
                _n += 1;
            }
            use chrono::Timelike;
            out.push_str(&format!("{:02}", dt.hour()));
        } else if c == 'm' {
            let mut _n = 1usize;
            while chars.peek() == Some(&'m') {
                chars.next();
                _n += 1;
            }
            use chrono::Timelike;
            out.push_str(&format!("{:02}", dt.minute()));
        } else if c == 's' {
            let mut _n = 1usize;
            while chars.peek() == Some(&'s') {
                chars.next();
                _n += 1;
            }
            use chrono::Timelike;
            out.push_str(&format!("{:02}", dt.second()));
        } else if c == 'S' {
            let mut n = 1usize;
            while chars.peek() == Some(&'S') {
                chars.next();
                n += 1;
            }
            let ms = dt.timestamp_subsec_millis();
            let digits = n.min(3).max(1);
            match digits {
                1 => out.push_str(&format!("{}", (ms / 100) % 10)),
                2 => out.push_str(&format!("{:02}", (ms / 10) % 100)),
                _ => out.push_str(&format!("{:03}", ms % 1000)),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// ISO-8601 string for upload JSON (UTC), matching Java `Instant.toString()` style.
pub fn timestamp_iso_utc(ts_ms: i64) -> String {
    DateTime::from_timestamp_millis(ts_ms)
        .map(|dt| dt.with_timezone(&Utc).to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_pattern_three_digit_ms() {
        let s = format_timestamp_ms(1_700_000_000_123, "yyyy-MM-dd HH:mm:ss.SSS");
        assert!(s.contains(".123") || s.ends_with("123"));
    }
}
