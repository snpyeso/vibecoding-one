pub fn mask_secret(secret: &str) -> String {
    let s = secret.trim();
    if s.is_empty() {
        return String::new();
    }

    let len = s.chars().count();
    if len <= 8 {
        return "****".to_string();
    }

    // Preserve prefix if sk- or similar, show first few and last 4
    if s.starts_with("sk-") && len > 10 {
        let prefix = &s[..7.min(len)];
        let suffix = &s[len - 4..];
        format!("{}****{}", prefix, suffix)
    } else if s.starts_with("AIzaSy") && len > 10 {
        let prefix = &s[..8.min(len)];
        let suffix = &s[len - 4..];
        format!("{}****{}", prefix, suffix)
    } else {
        let prefix = &s[..3.min(len)];
        let suffix = &s[len - 4..];
        format!("{}****{}", prefix, suffix)
    }
}

pub fn is_masked(val: &str) -> bool {
    let s = val.trim();
    s.contains("****") || s.contains("***")
}

pub fn resolve_secret(submitted: Option<&str>, existing: Option<&str>) -> Option<String> {
    match submitted {
        None => existing.map(|s| s.to_string()),
        Some(sub) => {
            let trimmed = sub.trim();
            if trimmed.is_empty() {
                None
            } else if is_masked(trimmed) {
                // If masked string was submitted back, retain existing key
                existing.map(|s| s.to_string())
            } else {
                Some(trimmed.to_string())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mask_secret() {
        assert_eq!(mask_secret(""), "");
        assert_eq!(mask_secret("12345"), "****");
        
        let openai_key = "sk-mock-sample-secret-key-1234567890";
        let masked_openai = mask_secret(openai_key);
        assert!(masked_openai.contains("****"));
        assert!(masked_openai.starts_with("sk-mock"));
        assert!(masked_openai.ends_with("7890"));
        assert_ne!(masked_openai, openai_key);

        let gemini_key = "AIzaSyMockSampleSecretKey12345678";
        let masked_gemini = mask_secret(gemini_key);
        assert!(masked_gemini.contains("****"));
        assert!(masked_gemini.starts_with("AIzaSyMo"));
        assert_ne!(masked_gemini, gemini_key);
    }

    #[test]
    fn test_is_masked() {
        assert!(is_masked("sk-proj-****7890"));
        assert!(is_masked("****"));
        assert!(!is_masked("sk-mock-sample-secret-key-1234567890"));
    }

    #[test]
    fn test_resolve_secret() {
        let old_key = Some("sk-mock-original-secret-12345678");
        
        // Retain on None
        assert_eq!(resolve_secret(None, old_key), Some("sk-mock-original-secret-12345678".to_string()));

        // Retain on masked
        assert_eq!(
            resolve_secret(Some("sk-mock****5678"), old_key),
            Some("sk-mock-original-secret-12345678".to_string())
        );

        // Update on new plain key
        assert_eq!(
            resolve_secret(Some("sk-mock-new-secret-99999999"), old_key),
            Some("sk-mock-new-secret-99999999".to_string())
        );

        // Clear on empty
        assert_eq!(resolve_secret(Some(""), old_key), None);
    }
}
