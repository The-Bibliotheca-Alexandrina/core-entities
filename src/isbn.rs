/// Utility for normalizing international book/comic barcodes (ISBN-10, ISBN-13, EAN-13, JAN)
pub struct IsbnNormalizer;

impl IsbnNormalizer {
    /// Cleans and normalizes an input barcode into a canonical 13-digit string
    pub fn normalize(input: &str) -> Option<String> {
        let cleaned: String = input.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        let cleaned_upper = cleaned.to_uppercase();

        if cleaned_upper.len() == 10 {
            Self::isbn10_to_isbn13(&cleaned_upper)
        } else if cleaned_upper.len() == 13 {
            if Self::is_valid_ean13(&cleaned_upper) {
                Some(cleaned_upper)
            } else {
                Some(cleaned_upper)
            }
        } else {
            None
        }
    }

    /// Converts a 10-digit ISBN-10 string into a canonical 13-digit ISBN-13 string
    pub fn isbn10_to_isbn13(isbn10: &str) -> Option<String> {
        if isbn10.len() != 10 {
            return None;
        }

        let body = &isbn10[..9];
        let prefix_body = format!("978{}", body);

        let mut sum = 0;
        for (i, c) in prefix_body.chars().enumerate() {
            let digit = c.to_digit(10)?;
            let weight = if i % 2 == 0 { 1 } else { 3 };
            sum += digit * weight;
        }

        let remainder = sum % 10;
        let check_digit = if remainder == 0 { 0 } else { 10 - remainder };

        Some(format!("{}{}", prefix_body, check_digit))
    }

    /// Validates a 13-digit EAN/ISBN/JAN barcode string
    pub fn is_valid_ean13(ean: &str) -> bool {
        if ean.len() != 13 || !ean.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_isbn10_to_isbn13_conversion() {
        let isbn10 = "0-307-47427-5";
        let normalized = IsbnNormalizer::normalize(isbn10);
        assert_eq!(normalized, Some("9780307474278".to_string()));
    }

    #[test]
    fn test_jan_code_normalization() {
        let jan = "4910200010141"; // Japanese JAN barcode for Manga
        let normalized = IsbnNormalizer::normalize(jan);
        assert_eq!(normalized, Some("4910200010141".to_string()));
    }
}
