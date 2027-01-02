/// An answer being typed, with the cursor between two of its characters.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TextField {
    characters: Vec<char>,
    cursor: usize,
}

impl TextField {
    pub fn new(initial: &str) -> Self {
        let characters: Vec<char> = initial.chars().collect();
        let cursor = characters.len();

        Self { characters, cursor }
    }

    pub fn text(&self) -> String {
        self.characters.iter().collect()
    }

    pub fn characters(&self) -> &[char] {
        &self.characters
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Adds what was typed or pasted at the cursor. A pasted line break or tab is left out, since an
    /// answer is one line.
    pub fn insert(&mut self, text: &str) {
        for character in text.chars().filter(|character| !character.is_control()) {
            self.characters.insert(self.cursor, character);
            self.cursor += 1;
        }
    }

    pub fn delete_before(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.characters.remove(self.cursor);
        }
    }

    pub fn delete_after(&mut self) {
        if self.cursor < self.characters.len() {
            self.characters.remove(self.cursor);
        }
    }

    pub fn delete_to_start(&mut self) {
        self.characters.drain(..self.cursor);
        self.cursor = 0;
    }

    pub fn delete_word_before(&mut self) {
        let before = &self.characters[..self.cursor];
        let word_end = before
            .iter()
            .rposition(|character| !character.is_whitespace())
            .map_or(0, |index| index + 1);
        let word_start = before[..word_end]
            .iter()
            .rposition(|character| character.is_whitespace())
            .map_or(0, |index| index + 1);
        self.characters.drain(word_start..self.cursor);
        self.cursor = word_start;
    }

    pub fn move_left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn move_right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.characters.len());
    }

    pub fn move_to_start(&mut self) {
        self.cursor = 0;
    }

    pub fn move_to_end(&mut self) {
        self.cursor = self.characters.len();
    }
}

#[cfg(test)]
mod tests {
    use super::TextField;

    #[test]
    fn edits_the_saved_answer_from_its_end() {
        let mut field = TextField::new("localhost:3500");
        for _ in 0..4 {
            field.delete_before();
        }
        field.insert("41ü");
        field.move_left();
        field.delete_after();
        field.insert("00\n");

        assert_eq!(field.text(), "localhost:4100");
        assert_eq!(field.cursor(), 14);
    }

    #[test]
    fn stays_inside_an_empty_answer() {
        let mut field = TextField::new("");
        field.delete_before();
        field.delete_after();
        field.move_left();
        field.move_right();
        field.delete_word_before();
        field.delete_to_start();

        assert_eq!(field, TextField::default());
    }

    #[test]
    fn deletes_the_word_before_the_cursor_and_everything_before_it() {
        let mut field = TextField::new("one two  ");
        field.delete_word_before();
        assert_eq!(field.text(), "one ");

        field.move_left();
        field.delete_to_start();
        assert_eq!(field.text(), " ");
        assert_eq!(field.cursor(), 0);
    }
}
