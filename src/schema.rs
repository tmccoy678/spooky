pub const VERSION_LINE: &str = "# spooky-schema: 1";

pub fn require(input: &str) -> Result<(), String> {
    let first = input
        .lines()
        .find(|line| !line.trim().is_empty())
        .ok_or("input is empty")?;
    if first != VERSION_LINE {
        return Err(format!(
            "first nonempty line must be {VERSION_LINE}; schema changes never apply silently"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_is_explicit() {
        assert!(require("# spooky-schema: 1\nheader\n").is_ok());
        assert!(require("header\n").is_err());
        assert!(require("# spooky-schema: 2\nheader\n").is_err());
    }
}
