use std::time::Duration;

pub const AUTO_SEARCH_DELAY: Duration = Duration::from_millis(350);

/// Cada edição ou busca imediata invalida os temporizadores e resultados anteriores.
#[derive(Default)]
pub struct SearchInput(u64);

impl SearchInput {
    pub fn edit(&mut self, text: &str) -> Option<u64> {
        self.0 += 1;
        crate::parse(text).map(|_| self.0)
    }

    pub fn start(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }

    pub fn is_current(&self, request: u64) -> bool {
        request == self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_last_valid_edit_triggers_search() {
        let mut input = SearchInput::default();
        let first = input.edit("https://youtu.be/abc").unwrap();
        let last = input.edit("https://open.qobuz.com/track/123").unwrap();
        assert!(!input.is_current(first));
        assert!(input.is_current(last));
        assert!(input.edit("texto").is_none());
        assert!(!input.is_current(last));
    }

    #[test]
    fn immediate_search_supersedes_timer_and_clear_discards_result() {
        let mut input = SearchInput::default();
        let timer = input.edit("spotify:track:abc").unwrap();
        let request = input.start();
        assert!(!input.is_current(timer));
        assert!(input.is_current(request));
        assert!(input.edit("").is_none());
        assert!(!input.is_current(request));
    }
}
