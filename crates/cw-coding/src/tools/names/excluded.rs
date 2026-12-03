//! The names no pick may give, as the extension's `excludedKeys` and
//! `withoutNames` (0.5.0) tell them: the entries of the user's list "Excluded
//! names" (one per line, or between commas or semicolons of any script; a space
//! separates nothing), a whole first name or surname each, and the names of the
//! chat's people. Compared by `plain_name`, so capitals and accents do not matter.

use std::collections::HashSet;

use cw_library::cards::plain_name;

use super::database::Entry;

/// What separates the entries of the user's list.
const SEPARATORS: [char; 14] = [
    '\n', ',', '\u{60c}', '\u{ff0c}', '\u{3001}', '\u{ff64}', ';', '\u{37e}', '\u{ff1b}',
    '\u{61b}', '\u{1364}', '\u{204f}', '\u{fe54}', '\u{fe14}',
];

/// The plain spellings of the names no pick may give.
#[derive(Debug, Default)]
pub(crate) struct Excluded(HashSet<String>);

impl Excluded {
    /// The names of the user's `list`, and of each name of `people` the words
    /// it begins with and those it ends with (a first or last name may be
    /// several: Da Cruz), never a particle between them.
    pub(crate) fn new(list: &str, people: &[String]) -> Self {
        let mut keys: HashSet<String> = list.split(SEPARATORS).map(plain_name).collect();
        for name in people {
            let words: Vec<String> = name
                .split_whitespace()
                .map(plain_name)
                .filter(|word| !word.is_empty())
                .collect();
            for at in 0..words.len() {
                keys.insert(words[..=at].concat());
                keys.insert(words[at..].concat());
            }
        }
        keys.remove("");
        Self(keys)
    }

    /// `entries` but the excluded ones.
    pub(crate) fn without<'a>(&self, entries: &'a [Entry]) -> Vec<&'a Entry> {
        entries
            .iter()
            .filter(|entry| self.0.is_empty() || !self.0.contains(&plain_name(&entry.name)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn people(names: &[&str]) -> Excluded {
        let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
        Excluded::new("", &names)
    }

    fn left(excluded: &Excluded, names: &[&str]) -> Vec<String> {
        let entries: Vec<Entry> = names
            .iter()
            .map(|name| Entry {
                name: name.to_string(),
                ..Entry::default()
            })
            .collect();
        let left = excluded.without(&entries);
        left.into_iter().map(|entry| entry.name.clone()).collect()
    }

    /// The extension's R15-1.
    #[test]
    fn an_excluded_name_is_a_whole_name_in_any_capitals_accents_or_script() {
        let list = "  chloe,TIFFANY\r\nLeo، ليلى，李 、มานี,, \n -";
        let names = [
            "Chloé",
            "Tiffany",
            "Leo",
            "Leon",
            "ليلى",
            "李",
            "มานี",
            "R2-D2",
            "42",
        ];
        assert_eq!(
            left(&Excluded::new(list, &[]), &names),
            ["Leon", "R2-D2", "42"]
        );
        let list = "Chloe; Tiffany；Leo؛ Mary Ann";
        let names = ["Chloe", "Tiffany", "Leo", "Mary", "Ann", "Mary Ann"];
        assert_eq!(left(&Excluded::new(list, &[]), &names), ["Mary", "Ann"]);
    }

    /// The extension's R15-1.
    #[test]
    fn a_name_in_plain_letters_excludes_the_one_with_letters_of_its_own() {
        let list =
            "soren, Voss, Blazej, Saevar, ASLIHAN, Arnfridur, Athena, Hasan, Kahai, Loeuiz, Do";
        let names = [
            "Søren",
            "Voß",
            "Błażej",
            "Sævar",
            "Aslıhan",
            "Arnfríður",
            "Aþena",
            "Həsən",
            "Kahaʻi",
            "Lœuiz",
            "Đỗ",
        ];
        assert!(left(&Excluded::new(list, &[]), &names).is_empty());
    }

    /// The extension's R4.
    #[test]
    fn of_a_persons_name_the_words_it_begins_and_ends_with_are_taken() {
        let names = ["Văn", "Dela", "Ludwig", "Beethoven", "Pell", "Ana", "Cruz"];
        let taken = people(&["Ludwig van Beethoven", "Pell", "- Ana de la Cruz -", ""]);
        assert_eq!(left(&taken, &names), ["Văn", "Dela"]);
        let names = ["Ahura Mazda", "Aida Marcela", "Da Cruz", "Marcela", "Da"];
        let taken = people(&["Ahura Mazda", "Aida Marcela Pell", "Ana Da Cruz"]);
        assert_eq!(left(&taken, &names), ["Marcela", "Da"]);
        let names = ["Anna-Lena", "Voß", "Mr", "Crane", "Anna", "Lena"];
        let taken = people(&["Anna-Lena Voß", "Mr. Crane"]);
        assert_eq!(left(&taken, &names), ["Anna", "Lena"]);
    }
}
