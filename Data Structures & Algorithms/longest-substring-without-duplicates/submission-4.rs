use std::collections::{HashMap, hash_map::Entry};

impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        let letters = s.as_bytes();
        if letters.is_empty() || letters.len() == 1 {
            return letters.len() as i32;
        }

        let mut longest = 0;
        let mut front = 0;
        let mut end = 0;
        let mut char_and_index = HashMap::from([(letters[0], 0)]);
        while end != letters.len() - 1 {
            end += 1;
            let end_char = letters[end];

            match char_and_index.entry(end_char) {
                Entry::Occupied(mut c) => {
                    if *c.get() >= front {
                        front = *c.get() + 1;
                        *c.get_mut() = end;
                    }
                }
                Entry::Vacant(c) => {
                    c.insert(end);
                }
            }

            longest = longest.max(end - front + 1);
        }

        longest as i32
    }
}
