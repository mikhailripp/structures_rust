/// Struct for checking whether a string has matching parantheses.
/// Members can be reused between invocations.
///
/// Must implement the `Default` trait.
#[derive(Debug, Default)]
pub struct ParenthesesMatcher {
    parentheses_stack: Vec<u8>,
}
impl ParenthesesMatcher {
    /// Check if the parentheses are balanced, return Ok(()) if true,
    /// else Err(idx), where idx is the 0-based index of the first mismatched
    /// character in input.
    ///
    /// Ignore any characters that are not  one of the parenthesis matched below
    /// Parenthesis (in format <open_char><close_char>,...):
    //  (),[],{}
    pub fn check(&mut self, input: &str) -> Result<(), usize> {
        self.parentheses_stack.clear();
        for (index, &input_byte) in input.as_bytes().iter().enumerate() {
            match input_byte {
                b'(' | b'[' | b'{' => self.parentheses_stack.push(input_byte),
                b'}' => {
                    if self.parentheses_stack.pop() != Some(b'{') {
                        return Err(index);
                    }
                }
                b')' => {
                    if self.parentheses_stack.pop() != Some(b'(') {
                        return Err(index);
                    }
                }
                b']' => {
                    if self.parentheses_stack.pop() != Some(b'[') {
                        return Err(index);
                    }
                }
                _ => {}
            }
        }
        if !self.parentheses_stack.is_empty() {
            Err(input.len())
        } else {
            Ok(())
        }
    }
}
