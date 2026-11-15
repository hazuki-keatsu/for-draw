use crate::interpreter::color_string::ColorString;

pub(super) const DEFAULT_MAX_STEP: usize = 1024;

pub(super) struct ConfigTable {
    pub(super) max_step: usize,
    pub(super) canvas_padding: [f64; 4],
    pub(super) fill: ColorString,
    pub(super) stroke: usize,
    pub(super) background: ColorString,
    pub(super) accuracy: usize,
}

impl Default for ConfigTable {
    fn default() -> Self {
        Self {
            background: ColorString::white(),
            accuracy: 2,
            canvas_padding: [1.0, 1.0, 1.0, 1.0],
            max_step: DEFAULT_MAX_STEP,
            fill: ColorString::black(),
            stroke: 1,
        }
    }
}
