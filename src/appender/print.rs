use crate::config::XilLogConfig;
use crate::entity::XilLogEntity;
use crate::util::ansi::{self, color_disabled_by_env};

pub struct XilLogPrintAppender {
    use_color: bool,
}

impl XilLogPrintAppender {
    pub fn new<C: XilLogConfig + ?Sized>(cfg: &C) -> Self {
        let use_color = !color_disabled_by_env() && cfg.color_enabled();
        Self { use_color }
    }

    pub fn append(&self, entity: &XilLogEntity) {
        if self.use_color {
            println!("{}", ansi::colorize(entity.level, &entity.basic_log));
        } else {
            println!("{}", entity.basic_log);
        }
    }
}
