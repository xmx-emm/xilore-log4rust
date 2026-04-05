use crate::entity::XilLogLevelSwitch;

/// Parse comma-separated targets: `print`, `write`, `upload` (case-insensitive).
pub fn parse_level_switch(value: &str) -> XilLogLevelSwitch {
    let value = value.trim();
    if value.is_empty() {
        return XilLogLevelSwitch::default();
    }
    let mut print = false;
    let mut write = false;
    let mut upload = false;
    for part in value.split(',') {
        let p = part.trim().to_ascii_lowercase();
        match p.as_str() {
            "print" => print = true,
            "write" => write = true,
            "upload" => upload = true,
            _ => {}
        }
    }
    XilLogLevelSwitch {
        print,
        write,
        upload,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_all_false() {
        let s = parse_level_switch("");
        assert!(!s.print && !s.write && !s.upload);
    }

    #[test]
    fn parse_mixed() {
        let s = parse_level_switch("print, write, UPLOAD");
        assert!(s.print && s.write && s.upload);
    }
}
