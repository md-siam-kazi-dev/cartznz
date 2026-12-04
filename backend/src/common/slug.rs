//! URL slug helpers shared by categories and products.

/// Convert arbitrary text into a URL slug: lowercase ASCII letters and
/// digits kept, every other run of characters collapsed to a single `-`,
/// leading/trailing `-` trimmed. Falls back to `"item"` when nothing
/// usable remains (e.g. a name made only of punctuation).
pub fn slugify(input: &str) -> String {
    let mut slug = String::with_capacity(input.len());
    let mut last_was_dash = true; // also trims leading dashes
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_was_dash = false;
        } else if !last_was_dash {
            slug.push('-');
            last_was_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "item".to_string()
    } else {
        slug
    }
}

/// The candidate slug for attempt `n` (1-based): the base slug itself for
/// the first attempt, then `base-2`, `base-3`, …
pub fn suffixed_slug(base: &str, attempt: u32) -> String {
    if attempt <= 1 {
        base.to_string()
    } else {
        format!("{base}-{attempt}")
    }
}

/// Pick the first slug derived from `base` that is not in `existing`.
/// Pure helper used by the services (which check existence against the
/// database attempt-by-attempt with the same suffix scheme).
pub fn make_unique(base: &str, existing: &[String]) -> String {
    let mut attempt = 1;
    loop {
        let candidate = suffixed_slug(base, attempt);
        if !existing.iter().any(|s| s == &candidate) {
            return candidate;
        }
        attempt += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_basic_cases() {
        assert_eq!(slugify("Wireless Headphones"), "wireless-headphones");
        assert_eq!(slugify("Home & Living"), "home-living");
        assert_eq!(slugify("  T-Shirt (Men's)  "), "t-shirt-men-s");
        assert_eq!(slugify("Café Mug"), "caf-mug");
        assert_eq!(slugify("USB-C Cable 2m"), "usb-c-cable-2m");
    }

    #[test]
    fn slugify_fallback_for_empty_results() {
        assert_eq!(slugify(""), "item");
        assert_eq!(slugify("!!!"), "item");
        assert_eq!(slugify("---"), "item");
    }

    #[test]
    fn suffix_scheme() {
        assert_eq!(suffixed_slug("mug", 1), "mug");
        assert_eq!(suffixed_slug("mug", 2), "mug-2");
        assert_eq!(suffixed_slug("mug", 3), "mug-3");
    }

    #[test]
    fn make_unique_picks_first_free_candidate() {
        let existing = vec!["mug".to_string(), "mug-2".to_string()];
        assert_eq!(make_unique("mug", &existing), "mug-3");
        assert_eq!(make_unique("cup", &existing), "cup");
        assert_eq!(make_unique("mug", &[]), "mug");
    }
}
