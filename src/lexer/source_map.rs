use crate::lexer::token::Position;

pub struct SourceMap {
    line_starts: Vec<usize>
}

impl SourceMap {
    pub fn new(source: &str) -> Self {
        Self {
            line_starts: std::iter::once(0).chain(
                source.chars()
                    .enumerate()
                    .filter_map(|(i, char)| if char == '\n' { Some(i + 1) } else { None })
            ).collect()
        }
    }

    pub fn position(&self, index: usize) -> Position {
        let line_idx = self.line_starts.partition_point(|&i| index >= i) - 1;
        let char_idx = index - self.line_starts[line_idx];

        Position::new(line_idx + 1, char_idx + 1)
    }
}

#[cfg(test)]
#[path = "test/test_source_map.rs"]
mod test;