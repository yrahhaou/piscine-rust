pub fn talking(text: &str) -> &str {
    if text.chars().all(|c| !c.is_ascii_lowercase()) && text.chars().any(|c| c.is_ascii_uppercase()) {
        if text.ends_with('?') {
            return "Quiet, I am thinking!";
        } else {
            return "There is no need to yell, calm down!";
        }
    } else if text.ends_with('?') {
        return "Sure.";
    } else if text.trim().is_empty() {
        return "Just say something!";
    }
    "Interesting"
}

