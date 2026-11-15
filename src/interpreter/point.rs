use crate::interpreter::color_string::ColorString;

pub(super) struct Point {
    pub(super) color: ColorString,
    pub(super) stroke: usize,
    pub(super) position: (f64, f64),
}
