pub fn valid_name(name: &str) -> bool {
    let t = name.trim();
    !t.is_empty()
        && t.len() <= 255
        && !t.contains('/')
        && !t.contains('\\')
        && !t.contains('\0')
        && t != "."
        && t != ".."
}

/// Keep only safe characters for a display filename. The stored name is always
/// a random UUID, so this only affects what the user sees and the
/// Content-Disposition header of downloads.
pub fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| !c.is_control() && *c != '/' && *c != '\\')
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        "file".to_string()
    } else if trimmed.len() > 255 {
        trimmed.chars().take(255).collect()
    } else {
        trimmed.to_string()
    }
}
