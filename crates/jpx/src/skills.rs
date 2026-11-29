//! Offline agent instructions, carried by the binary rather than runtime files.

use anyhow::{Result, bail};
use serde::Serialize;

const INDEX: &str = include_str!("../skills/index.md");

/// Shipped topics in index order: `(topic, installable SKILL.md)`.
const TOPICS: &[(&str, &str)] = &[
    (
        "pipelines",
        include_str!("../skills/jpx-pipelines/SKILL.md"),
    ),
    (
        "query-libraries",
        include_str!("../skills/jpx-query-libraries/SKILL.md"),
    ),
    (
        "shell-quoting",
        include_str!("../skills/jpx-shell-quoting/SKILL.md"),
    ),
    (
        "output-tables",
        include_str!("../skills/jpx-output-tables/SKILL.md"),
    ),
    (
        "debugging-queries",
        include_str!("../skills/jpx-debugging-queries/SKILL.md"),
    ),
    (
        "large-documents",
        include_str!("../skills/jpx-large-documents/SKILL.md"),
    ),
];

/// Field order is fixed by these structs so the JSON output does not depend on
/// whether another crate in the build enables `serde_json/preserve_order`.
#[derive(Serialize)]
struct IndexDocument<'a> {
    topics: Vec<&'a str>,
    content: &'a str,
}

#[derive(Serialize)]
struct SearchMatch<'a> {
    topic: &'a str,
    description: &'a str,
}

#[derive(Serialize)]
struct SearchDocument<'a> {
    query: &'a str,
    matches: Vec<SearchMatch<'a>>,
}

#[derive(Serialize)]
struct TopicDocument<'a> {
    topic: &'a str,
    content: &'a str,
}

fn render<T: Serialize>(document: &T, compact: bool) -> Result<String> {
    Ok(if compact {
        serde_json::to_string(document)?
    } else {
        serde_json::to_string_pretty(document)?
    })
}

/// The `description:` value from a topic's SKILL.md frontmatter.
fn description(content: &str) -> &str {
    content
        .lines()
        .skip(1)
        .take_while(|line| *line != "---")
        .find_map(|line| line.strip_prefix("description: "))
        .unwrap_or("")
}

fn topic_names() -> String {
    TOPICS
        .iter()
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Topics whose name or description contains any word of `query`, ignoring
/// case, ranked by how many words they contain (index order breaks ties).
/// Words shorter than three characters are ignored unless nothing else is left.
fn search(query: &str) -> Vec<SearchMatch<'static>> {
    let all: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let long: Vec<String> = all.iter().filter(|w| w.len() >= 3).cloned().collect();
    let words = if long.is_empty() { all } else { long };
    let mut ranked: Vec<(usize, SearchMatch<'static>)> = TOPICS
        .iter()
        .filter_map(|(name, content)| {
            let description = description(content);
            let haystack = format!("{name} {description}").to_lowercase();
            let hits = words
                .iter()
                .filter(|word| haystack.contains(word.as_str()))
                .count();
            (hits > 0).then_some((
                hits,
                SearchMatch {
                    topic: name,
                    description,
                },
            ))
        })
        .collect();
    // Stable sort keeps index order among equal scores.
    ranked.sort_by_key(|(hits, _)| std::cmp::Reverse(*hits));
    ranked.into_iter().map(|(_, m)| m).collect()
}

pub(crate) fn print(request: &[String], json: bool, compact: bool) -> Result<()> {
    let topic = match request {
        [] => "",
        [first, query] if first == "search" => return print_search(query, json, compact),
        [first] if first == "search" => {
            bail!("Use --skills search <query>, such as: jpx --skills search csv")
        }
        [topic] => topic.as_str(),
        _ => unreachable!("main rejects a second value except after search"),
    };
    let content = if topic.is_empty() {
        INDEX
    } else {
        match TOPICS.iter().find(|(name, _)| *name == topic) {
            Some((_, content)) => content,
            None => {
                bail!(
                    "Unknown skills topic '{topic}'. Use --skills to list available topics: {}.",
                    topic_names()
                )
            }
        }
    };

    if json || compact {
        let rendered = if topic.is_empty() {
            render(
                &IndexDocument {
                    topics: TOPICS.iter().map(|(name, _)| *name).collect(),
                    content,
                },
                compact,
            )?
        } else {
            render(&TopicDocument { topic, content }, compact)?
        };
        println!("{rendered}");
    } else {
        // Preserve the installable SKILL.md exactly, including its frontmatter.
        print!("{content}");
    }
    Ok(())
}

fn print_search(query: &str, json: bool, compact: bool) -> Result<()> {
    let matches = search(query);
    if json || compact {
        println!("{}", render(&SearchDocument { query, matches }, compact)?);
        return Ok(());
    }
    if matches.is_empty() {
        println!(
            "No skills topics match '{query}'. Topics: {}.",
            topic_names()
        );
        return Ok(());
    }
    for m in &matches {
        println!("- `{}`: {}", m.topic, m.description);
    }
    println!("\nRead one with `jpx --skills <topic>`.");
    Ok(())
}
