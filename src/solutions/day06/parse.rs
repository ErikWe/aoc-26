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
    id: &'a str,
    neighbors: Vec<&'a str>,
}

pub fn parse_connections(text: &str) -> Result<HashMap<&str, HashSet<&str>>, ParseError<'_>> {
    let mut connections: HashMap<&str, HashSet<&str>> = HashMap::new();

    for line_text in text.lines() {
        let connection = parse_connection(line_text).ok_or(ParseError {
            input_text: line_text,
        })?;

        for neighbor in &connection.neighbors {
            connections
                .entry(connection.id)
                .or_default()
                .insert(neighbor);

            connections
                .entry(neighbor)
                .or_default()
                .insert(connection.id);
        }
    }

    Ok(connections)
}

fn parse_connection(text: &str) -> Option<Connection<'_>> {
    let Some((id, neighbors)) = text.split_once("-") else {
        return None;
    };

    let neighbors = neighbors.split(",");

    Some(Connection {
        id,
        neighbors: neighbors.collect(),
    })
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("7-8", Connection { id: "7", neighbors: vec!["8"] })]
    #[case("6-9,8", Connection { id: "6", neighbors: vec!["9", "8"] })]
    fn parse_connection(#[case] text: &str, #[case] expected: Connection) {
        let result = super::parse_connection(text).unwrap();

        assert_eq!(result, expected);
    }
}
