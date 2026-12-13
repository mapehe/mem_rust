/// A parsed client command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Get(String),
    Set { key: String, value: String },
    Del(String),
}

/// Errors that can occur while parsing a command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    UnknownCommand(String),
    MissingKey,
    MissingValue,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::Empty => write!(f, "empty command"),
            ParseError::UnknownCommand(cmd) => write!(f, "unknown command: {cmd}"),
            ParseError::MissingKey => write!(f, "missing key"),
            ParseError::MissingValue => write!(f, "missing value"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parse a single line of input into a [`Command`].
///
/// Commands are case-insensitive and space-separated:
/// `GET <key>`, `SET <key> <value>`, `DEL <key>`.
/// The value may contain spaces; everything after the key is the value.
pub fn parse_command(input: &str) -> Result<Command, ParseError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(ParseError::Empty);
    }

    let mut parts = input.splitn(3, ' ');
    let cmd = parts.next().expect("input is non-empty");

    match cmd.to_ascii_uppercase().as_str() {
        "GET" => {
            let key = next_arg(&mut parts).ok_or(ParseError::MissingKey)?;
            Ok(Command::Get(key.to_string()))
        }
        "SET" => {
            let key = next_arg(&mut parts).ok_or(ParseError::MissingKey)?;
            let value = parts.next().ok_or(ParseError::MissingValue)?;
            Ok(Command::Set {
                key: key.to_string(),
                value: value.to_string(),
            })
        }
        "DEL" => {
            let key = next_arg(&mut parts).ok_or(ParseError::MissingKey)?;
            Ok(Command::Del(key.to_string()))
        }
        other => Err(ParseError::UnknownCommand(other.to_string())),
    }
}

/// Return the next argument, treating an empty string as absent.
fn next_arg<'a, I>(parts: &mut I) -> Option<&'a str>
where
    I: Iterator<Item = &'a str>,
{
    parts.next().filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_get() {
        assert_eq!(parse_command("GET foo"), Ok(Command::Get("foo".into())));
    }

    #[test]
    fn parses_set_with_spaces_in_value() {
        assert_eq!(
            parse_command("SET foo bar baz"),
            Ok(Command::Set {
                key: "foo".into(),
                value: "bar baz".into(),
                // value keeps everything after the key
            })
        );
    }

    #[test]
    fn parses_del() {
        assert_eq!(parse_command("DEL foo"), Ok(Command::Del("foo".into())));
    }

    #[test]
    fn commands_are_case_insensitive() {
        assert_eq!(parse_command("get foo"), Ok(Command::Get("foo".into())));
        assert_eq!(parse_command("SeT k v"), Ok(Command::Set { key: "k".into(), value: "v".into() }));
        assert_eq!(parse_command("dEl foo"), Ok(Command::Del("foo".into())));
    }

    #[test]
    fn tolerates_trailing_newline_and_spaces() {
        assert_eq!(parse_command("GET foo\r\n"), Ok(Command::Get("foo".into())));
        assert_eq!(parse_command("  DEL foo  "), Ok(Command::Del("foo".into())));
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(parse_command(""), Err(ParseError::Empty));
        assert_eq!(parse_command("   \n"), Err(ParseError::Empty));
    }

    #[test]
    fn rejects_unknown_command() {
        assert_eq!(
            parse_command("PING"),
            Err(ParseError::UnknownCommand("PING".into()))
        );
    }

    #[test]
    fn rejects_missing_key() {
        assert_eq!(parse_command("GET"), Err(ParseError::MissingKey));
        assert_eq!(parse_command("DEL "), Err(ParseError::MissingKey));
        assert_eq!(parse_command("SET"), Err(ParseError::MissingKey));
    }

    #[test]
    fn rejects_missing_value() {
        assert_eq!(parse_command("SET foo"), Err(ParseError::MissingValue));
    }
}