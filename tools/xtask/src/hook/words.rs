// SPDX-License-Identifier: Apache-2.0
//! Reads a shell line as text: its simple commands, each as its words with the quotes taken off. Nothing is run or expanded.
//!
//! What stands in `$(…)`, in backticks and in a subshell is read as commands of its own. A redirection and the file that it names are no words. What a here-document holds is read where a shell is fed it, and is text otherwise.

use std::iter::Peekable;
use std::str::Chars;

/// The programs that run the text that they are given.
pub(super) const SHELLS: [&str; 4] = ["bash", "dash", "sh", "zsh"];

/// What the next word is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Next {
    /// A word of the command.
    Word,
    /// The file or the text of a redirection.
    Target,
    /// The line that ends a here-document.
    Delimiter,
}

/// A line as it is read.
struct Reader<'a> {
    /// What is not read yet.
    text: Peekable<Chars<'a>>,
    /// The commands that were read.
    all: Vec<Vec<String>>,
    /// The lines that end the here-documents that start at the next line.
    due: Vec<String>,
}

/// A command as it is read.
struct Open {
    /// Its words so far.
    words: Vec<String>,
    /// The word that is being read.
    word: Option<String>,
    /// What that word is.
    next: Next,
}

/// Returns the simple commands of `line`.
pub(super) fn commands(line: &str) -> Vec<Vec<String>> {
    let mut reader = Reader {
        text: line.chars().peekable(),
        all: Vec::new(),
        due: Vec::new(),
    };
    reader.list(None);
    reader.all
}

impl Reader<'_> {
    /// Reads commands to the end of the text, or to the character that closes them.
    fn list(&mut self, close: Option<char>) {
        let mut open = Open {
            words: Vec::new(),
            word: None,
            next: Next::Word,
        };
        while let Some(read) = self.text.next() {
            if Some(read) == close {
                break;
            }
            match read {
                ' ' | '\t' => self.end_word(&mut open),
                '\n' | ';' | '&' | '|' | '(' | ')' => {
                    self.end_command(&mut open);
                    if read == '(' {
                        self.list(Some(')'));
                    } else if read == '\n' {
                        self.documents();
                    }
                }
                '<' | '>' => self.redirection(read, &mut open),
                '#' if open.word.is_none() => {
                    while self.text.next_if(|&next| next != '\n').is_some() {}
                }
                _ => {
                    let word = open.word.get_or_insert_default();
                    self.part(read, word);
                }
            }
        }
        self.end_command(&mut open);
    }

    /// Adds to `word` what `read` opens: a quoted text, a command's output, or itself.
    fn part(&mut self, read: char, word: &mut String) {
        match read {
            '\'' => word.extend(self.text.by_ref().take_while(|&next| next != '\'')),
            '"' => {
                while let Some(next) = self.text.next().filter(|&next| next != '"') {
                    match next {
                        '`' | '$' | '\\' => self.part(next, word),
                        _ => word.push(next),
                    }
                }
            }
            '\\' => word.extend(self.text.next().filter(|&next| next != '\n')),
            '`' => self.list(Some('`')),
            '$' if self.text.next_if_eq(&'(').is_some() => self.list(Some(')')),
            _ => word.push(read),
        }
    }

    /// Reads the sign of a redirection, whose first character is `read`.
    fn redirection(&mut self, read: char, open: &mut Open) {
        // The number before it is of the stream, and is no word.
        let stream = |word: &mut String| word.bytes().all(|byte| byte.is_ascii_digit());
        open.word.take_if(stream);
        self.end_word(open);
        let mut sign = read.to_string();
        while let Some(next) = self.text.next_if(|next| "<>&|-".contains(*next)) {
            sign.push(next);
        }
        open.next = match sign.as_str() {
            "<<" | "<<-" => Next::Delimiter,
            _ => Next::Target,
        };
    }

    /// Ends the word that is being read, if any.
    fn end_word(&mut self, open: &mut Open) {
        if let Some(word) = open.word.take() {
            match open.next {
                Next::Word => open.words.push(word),
                Next::Target => {}
                Next::Delimiter => self.due.push(word),
            }
            open.next = Next::Word;
        }
    }

    /// Ends the command that is being read, if any.
    fn end_command(&mut self, open: &mut Open) {
        self.end_word(open);
        if !open.words.is_empty() {
            self.all.push(std::mem::take(&mut open.words));
        }
    }

    /// Passes over the here-documents that start here, and reads the commands of one that a shell is fed.
    fn documents(&mut self) {
        let fed = self.all.last().is_some_and(|words| {
            let mut names = words.iter().map(|word| name(word));
            names.any(|name| SHELLS.contains(&name))
        });
        for ends in std::mem::take(&mut self.due) {
            let mut body = String::new();
            while self.text.peek().is_some() {
                let line: String = self
                    .text
                    .by_ref()
                    .take_while(|&next| next != '\n')
                    .collect();
                if line.trim_start_matches('\t') == ends {
                    break;
                }
                body += &(line + "\n");
            }
            if fed {
                self.all.extend(commands(&body));
            }
        }
    }
}

/// Returns the name of the program that a word starts.
pub(super) fn name(word: &str) -> &str {
    word.rsplit('/').next().unwrap_or(word)
}
