mod properties;

pub use properties::XilLogPropertiesConfig;

use crate::entity::XilLogExcludeItem;
use crate::level::XilLogLevel;

/// Configuration surface aligned with Java `XilLogConfig`.
pub trait XilLogConfig {
    fn path(&self) -> &str;
    fn file_prefix(&self) -> &str;
    fn write_flush_interval(&self) -> usize;
    fn date_format(&self) -> &str;
    fn detail(&self, level: XilLogLevel) -> String;
    fn upload_host(&self) -> &str;
    fn upload_token(&self) -> &str;
    fn charset(&self) -> &str;
    fn container_id(&self) -> &str;
    fn app_name(&self) -> &str;
    fn color_enabled(&self) -> bool;
    fn compress_width(&self) -> bool;
    fn log_exclude(&self) -> &[XilLogExcludeItem];
}

impl XilLogConfig for XilLogPropertiesConfig {
    fn path(&self) -> &str {
        self.path.as_str()
    }

    fn file_prefix(&self) -> &str {
        self.file_prefix.as_str()
    }

    fn write_flush_interval(&self) -> usize {
        self.write_flush_interval
    }

    fn date_format(&self) -> &str {
        self.date_format.as_str()
    }

    fn detail(&self, level: XilLogLevel) -> String {
        self.detail_string(level)
    }

    fn upload_host(&self) -> &str {
        self.upload_host.as_str()
    }

    fn upload_token(&self) -> &str {
        self.upload_token.as_str()
    }

    fn charset(&self) -> &str {
        self.charset.as_str()
    }

    fn container_id(&self) -> &str {
        self.container_id.as_str()
    }

    fn app_name(&self) -> &str {
        self.app_name.as_str()
    }

    fn color_enabled(&self) -> bool {
        self.color_enabled
    }

    fn compress_width(&self) -> bool {
        self.compress_width
    }

    fn log_exclude(&self) -> &[XilLogExcludeItem] {
        &self.exclude
    }
}
