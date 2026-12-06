use std::{
    collections::{HashMap, HashSet},
    fmt::{self, Display},
};

#[derive(Debug)]
pub struct ParseError<'a> {
    input_text: &'a str,
}

impl Display for ParseError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "could not parse connection from \"{}\"", self.input_text)
    }
}

impl std::error::Error for ParseError<'_> {}

#[derive(Debug, Eq, PartialEq)]
struct Connection<'a> {
    source: &'a str,
    targets: Vec<&'a str>,
}

pub fn parse_connections(text: &str) -> Result<HashMap<&str, HashSet<&str>>, ParseError<'_>> {
    let mut connections: HashMap<&str, HashSet<&str>> = HashMap::new();

    for line_text in text.lines() {
        let connection = parse_connection(line_text).ok_or(ParseError {
            input_text: line_text,
        })?;

        let targets: &mut HashSet<&str> = connections.entry(connection.source).or_default();

        for target in &connection.targets {
            targets.insert(target);
        }

        for target in &connection.targets {
            connections
                .entry(target)
                .or_default()
                .insert(connection.source);
        }
    }

    Ok(connections)
}

fn parse_connection(text: &str) -> Option<Connection<'_>> {
    let Some((source, targets)) = text.split_once("-") else {
        return None;
    };

    let targets = targets.split(",");

    Some(Connection {
        source,
        targets: targets.collect(),
    })
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("7-8", Connection { source: "7", targets: vec!["8"] })]
    #[case("6-9,8", Connection { source: "6", targets: vec!["9", "8"] })]
    fn parse_connection(#[case] text: &str, #[case] expected: Connection) {
        let result = super::parse_connection(text).unwrap();

        assert_eq!(result, expected);
    }
}
