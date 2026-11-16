#[derive(Clone, Copy, Debug)]
pub struct Offset(pub usize);

pub struct Source {
    pub src: Vec<u8>,
    pub file_name: String,
    line_starts: Vec<usize>,
}

impl Source {
    pub fn new(src: Vec<u8>, file_name: String) -> Self {
        let mut line_starts = vec![0];
        line_starts.extend(
            src.iter()
                .enumerate()
                .filter_map(|(i, &byte)| (byte == b'\n').then_some(i + 1)),
        );

        Self {
            src,
            file_name,
            line_starts,
        }
    }

    /// 0-based index
    pub fn line_col(&self, offset: &Offset) -> (usize, usize) {
        let offset = offset.0.min(self.src.len());
        let line_index = self.line_starts.partition_point(|&start| start <= offset) - 1;
        let line_start = self.line_starts[line_index];
        let column = String::from_utf8_lossy(&self.src[line_start..offset])
            .chars()
            .count();

        (line_index, column)
    }

    /// 0-based index
    pub fn get_line(&self, line_index: usize) -> String {
        let start = self.line_starts[line_index];
        let mut end = self
            .line_starts
            .get(line_index + 1)
            .copied()
            .unwrap_or(self.src.len());

        // The next line starts after '\n'. Strip it and a preceding '\r' for CRLF.
        if end > start && self.src[end - 1] == b'\n' {
            end -= 1;
            if end > start && self.src[end - 1] == b'\r' {
                end -= 1;
            }
        }

        String::from_utf8_lossy(&self.src[start..end]).into_owned()
    }
}
