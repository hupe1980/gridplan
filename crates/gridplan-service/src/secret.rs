//! Secrets from the environment.

/// The secret `name`: the variable of this name, or the file that `name_FILE` points to, as
/// container platforms mount them. `None` if neither is set.
///
/// # Errors
/// Both are set, the file cannot be read, or the value is empty. The message never holds the value.
pub fn secret(name: &str) -> Result<Option<String>, String> {
    from(name, |name| std::env::var(name).ok())
}

fn from(name: &str, variable: impl Fn(&str) -> Option<String>) -> Result<Option<String>, String> {
    let file = format!("{name}_FILE");
    let value = match (variable(name), variable(&file)) {
        (None, None) => return Ok(None),
        (Some(_), Some(_)) => return Err(format!("set {name} or {file}, not both")),
        (Some(value), None) => value,
        (None, Some(path)) => std::fs::read_to_string(path).map_err(|e| format!("{file}: {e}"))?,
    };
    match value.trim() {
        "" => Err(format!("{name} is set but empty")),
        value => Ok(Some(value.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::from;

    #[test]
    fn a_secret_has_one_source_and_is_never_silently_empty() {
        let file = std::env::temp_dir().join(format!("gridplan-secret-{}", std::process::id()));
        std::fs::write(&file, "from a file\n").unwrap_or_default();
        let path = file.to_string_lossy().into_owned();
        let read = |plain: Option<&str>, at: Option<&str>| {
            from("T", |name| if name == "T" { plain } else { at }.map(str::to_owned))
        };
        assert_eq!(read(None, None), Ok(None));
        assert_eq!(read(Some("x"), None), Ok(Some("x".into())));
        assert_eq!(read(None, Some(&path)), Ok(Some("from a file".into())));
        assert!(read(None, Some("/no/such/file")).is_err());
        assert!(read(Some(" "), None).is_err());
        let both = read(Some("hidden"), Some(&path)).err().unwrap_or_default();
        assert_eq!(both, "set T or T_FILE, not both");
        let _ = std::fs::remove_file(file);
    }
}
