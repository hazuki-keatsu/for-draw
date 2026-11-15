use csscolorparser::ParseColorError;

#[derive(Clone)]
pub struct ColorString(String);

impl ColorString {
    pub fn new(str: &str) -> Result<Self, ParseColorError> {
        // Just check format
        csscolorparser::parse(str)?;
        Ok(Self { 0: str.to_string() })
    }

    pub fn black() -> Self {
        Self {
            0: "#000".to_string(),
        }
    }

    pub fn white() -> Self {
        Self {
            0: "#fff".to_string(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
