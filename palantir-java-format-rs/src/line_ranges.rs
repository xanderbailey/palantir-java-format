#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineRange {
    pub start: usize,
    pub end: usize,
}

impl LineRange {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CharacterRange {
    pub start: usize,
    pub end: usize,
}

impl CharacterRange {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LineRanges {
    ranges: Vec<LineRange>,
}

impl LineRanges {
    pub fn new(ranges: Vec<LineRange>) -> Self {
        Self { ranges }
    }

    pub fn as_ranges(&self) -> &[LineRange] {
        &self.ranges
    }

    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    pub fn add_range(&mut self, range: LineRange) -> Result<(), crate::cli::UsageError> {
        if let Some(existing) = self
            .ranges
            .iter()
            .find(|existing| range.start < existing.end && existing.start < range.end)
        {
            return Err(crate::cli::UsageError::new(format!(
                "range overlap: {range:?} overlaps {existing:?}"
            )));
        }
        self.ranges.push(range);
        self.ranges.sort_by_key(|item| item.start);
        Ok(())
    }
}
