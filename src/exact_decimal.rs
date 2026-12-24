// Import the ordering type - Purpose: Decimals are totally ordered
use std::cmp::Ordering;

// Name the longest number text read - Purpose: Bound the work on hostile input
const LONGEST_TEXT: usize = 1000;
// Name the largest exponent read - Purpose: Keep arithmetic far from overflow
const LARGEST_EXPONENT: i64 = 100_000;

// Derive the usual traits - Purpose: Equal values have equal parts because the form is normal
#[derive(Clone, Debug, PartialEq, Eq)]
// Define the structure ExactDecimal - Purpose: The value is zero point digits times ten to the exponent
pub struct ExactDecimal {
    // Field holding the sign - Purpose: Never set for zero
    negative: bool,
    // Field holding the significant digits - Purpose: No leading or trailing zeros, empty for zero
    digits: String,
    // Field holding the exponent - Purpose: The position of the decimal point
    exponent: i64,
}

// Define the function exact_decimal_parse - Purpose: Read a decimal number keeping every written digit
pub fn exact_decimal_parse(text: &str) -> Option<ExactDecimal> {
    // Refuse overlong text - Purpose: Bounded work
    if text.len() > LONGEST_TEXT { return None; }
    // Split off the sign - Purpose: A plus sign is allowed
    let (negative, unsigned) = match text.strip_prefix('-') { Some(rest) => (true, rest), None => (false, text.strip_prefix('+').unwrap_or(text)) };
    // Split off the exponent - Purpose: Scientific notation is common in exports
    let (mantissa, power) = match unsigned.split_once(['e', 'E']) { Some((head, tail)) => (head, Some(tail)), None => (unsigned, None) };
    // Read the exponent - Purpose: Only a signed whole number within bounds
    let power: i64 = match power { Some(tail) => tail.parse().ok().filter(|value: &i64| value.abs() <= LARGEST_EXPONENT)?, None => 0 };
    // Split at the decimal point - Purpose: Whole and fraction parts
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    // Join the digits - Purpose: One digit string
    let joined = format!("{whole}{fraction}");
    // Refuse anything but digits - Purpose: No guessing about separators or words
    if joined.is_empty() || !joined.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
    // Drop leading zeros - Purpose: Normal form
    let leading = joined.trim_start_matches('0');
    // Drop trailing zeros - Purpose: Normal form
    let digits = leading.trim_end_matches('0').to_string();
    // Return zero in its one form - Purpose: Minus zero equals zero
    if digits.is_empty() { return Some(ExactDecimal { negative: false, digits, exponent: 0 }); }
    // Place the decimal point - Purpose: Count the zeros that were dropped
    let exponent = whole.len() as i64 - (joined.len() - leading.len()) as i64 + power;
    // Return the number - Purpose: Hand it to the caller
    Some(ExactDecimal { negative, digits, exponent })
}

// Define the function exact_decimal_text - Purpose: Write one normal text for each value
pub fn exact_decimal_text(value: &ExactDecimal) -> String {
    // Return zero simply - Purpose: It has no digits
    if value.digits.is_empty() { return "0".to_string(); }
    // Prepare the sign and the parts - Purpose: Shared by every layout
    let (sign, digits, exponent, count) = (if value.negative { "-" } else { "" }, value.digits.as_str(), value.exponent, value.digits.len() as i64);
    // Write very large or small values in scientific form - Purpose: Avoid thousands of zeros
    if !(-20..=40).contains(&exponent) { return format!("{sign}{}{}{}e{}", &digits[..1], if count > 1 { "." } else { "" }, &digits[1..], exponent - 1); }
    // Write a value below one - Purpose: Zeros after the point
    if exponent <= 0 { return format!("{sign}0.{}{digits}", "0".repeat((-exponent) as usize)); }
    // Write a whole number - Purpose: Zeros before the point
    if exponent >= count { return format!("{sign}{digits}{}", "0".repeat((exponent - count) as usize)); }
    // Write a mixed number - Purpose: The point falls inside the digits
    format!("{sign}{}.{}", &digits[..exponent as usize], &digits[exponent as usize..])
}

// Implement total ordering - Purpose: Compare without any rounding
impl Ord for ExactDecimal {
    // Define comparison - Purpose: Sign first, then magnitude
    fn cmp(&self, other: &Self) -> Ordering {
        // Compute each sign - Purpose: Minus one, zero or one
        let sign = |value: &ExactDecimal| if value.digits.is_empty() { 0 } else if value.negative { -1 } else { 1 };
        // Compare magnitudes - Purpose: Larger exponent first, then digits in text order
        let magnitude = (self.exponent, &self.digits).cmp(&(other.exponent, &other.digits));
        // Combine them - Purpose: Negative numbers reverse the magnitude order
        sign(self).cmp(&sign(other)).then(if self.negative { magnitude.reverse() } else { magnitude })
    }
}

// Implement partial ordering - Purpose: Required beside total ordering
impl PartialOrd for ExactDecimal {
    // Define comparison - Purpose: Delegate to the total order
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}
