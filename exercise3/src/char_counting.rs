/// Struct for counting the frequency of specific characters within a string.
/// Members can be reused between invocations.
///
/// Must implement the `Default` trait.
#[derive(Debug)]
pub struct CharCounter {
    counts_array: [u32; 128],
}
impl CharCounter {
    /// Counts the frequencies of characters in the input string and writes the results
    /// to `stats`, as pairs of (character, count). It can be assumed that `stats` is
    /// initially empty. The result is sorted, primary by count and secondary by character.
    ///
    /// Only alphanumeric ASCII characters are counted, other ASCII characters are ignored.
    /// All letters are interpreted as lower case.
    ///
    /// # Errors
    /// Returns an error if the input contains a non-ASCII character. The error contains the
    /// index of the first invalid character (this is unambiguous since all previous
    /// characters occupy exactly 1 byte).
    pub fn count_chars(&mut self, input: &str, stats: &mut Vec<(char, u32)>) -> Result<(), usize> {
        self.counts_array.fill(0);
        let input_bytes = input.as_bytes();
        for (index, &input_byte) in input_bytes.iter().enumerate() {
            if input_byte > 127 {
                return Err(index);
            }
            if input_byte.is_ascii_lowercase() || input_byte.is_ascii_digit() {
                self.counts_array[input_byte as usize] += 1;
                continue;
            }
            if input_byte.is_ascii_uppercase() {
                self.counts_array[(input_byte + 32) as usize] += 1;
            }
        }
        // stats.clear();
        for i in 0..128 {
            let count = self.counts_array[i];
            if count > 0 {
                stats.push((i as u8 as char, count));
            }
        }
        stats.sort_unstable_by(|first, second| {
            first.1.cmp(&second.1).then_with(|| first.0.cmp(&second.0))
        });
        Ok(())
    }
}

impl Default for CharCounter {
    fn default() -> Self {
        Self {
            counts_array: [0; 128],
        }
    }
}
