//
//! How the answers are shown.
//

use crate::{
    config::{Config, Find, Goal, Need},
    detect::State,
};
use std::fmt::Write;

/// The widest line of a list, in characters.
const WIDTH: usize = 80;

/// A need, and what was found out about it.
pub type Seen<'a> = (&'a Need, State);

/// Shows the goals with the names of their needs.
pub fn needs(config: &Config) -> String {
    let mut out = String::new();
    let alone: Vec<&str> = alone(config).map(|n| n.name.as_str()).collect();
    let name_width = width(config.goals.iter().map(|g| g.name.as_str()));
    for goal in &config.goals {
        list(&mut out, &goal.name, name_width, goal.needs.iter().map(String::as_str));
    }
    if !alone.is_empty() {
        out.push_str("\nWithout a goal:\n");
        list(&mut out, "", 0, alone.into_iter());
    }
    out
}

/// Shows how each need is detected.
pub fn needs_of(goals: &[&Goal], needs: &[&Need]) -> String {
    let mut out = String::new();
    for goal in goals {
        separate(&mut out);
        _ = writeln!(out, "{}", goal.name);
        let needs: Vec<_> = of(goal, needs, |n| n).collect();
        let name_width = width(needs.iter().map(|n| n.name.as_str()));
        for need in needs {
            _ = writeln!(out, "  {:name_width$}  {}", need.name, looked(need));
        }
    }
    get(&mut out, needs);
    out
}

/// Shows which goals are ready, and the names of what the others miss.
pub fn status(config: &Config, seen: &[Seen]) -> String {
    let mut out = String::new();
    let (mut ready, mut rest) = (Vec::new(), Vec::new());
    for goal in &config.goals {
        let needs: Vec<_> = of(goal, seen, |s| s.0).collect();
        let missing: Vec<_> = needs.iter().filter(|s| !s.1.is_found()).map(|s| mark(s)).collect();
        if missing.is_empty() {
            ready.push(goal.name.as_str());
        } else {
            let found = needs.len() - missing.len();
            rest.push((&goal.name, format!("{found} of {}", needs.len()), missing));
        }
    }
    if !ready.is_empty() {
        out.push_str("Ready:\n");
        list(&mut out, "", 0, ready.into_iter());
    }
    if !rest.is_empty() {
        separate(&mut out);
        out.push_str("Missing:\n");
        let name_width = width(rest.iter().map(|r| r.0.as_str()));
        let count_width = width(rest.iter().map(|r| r.1.as_str()));
        for (name, count, missing) in &rest {
            let label = format!("{name:name_width$}  {count:>count_width$}");
            list(&mut out, &label, label.len(), missing.iter().map(String::as_str));
        }
    }
    let alone: Vec<_> = alone(config)
        .filter_map(|n| seen.iter().find(|s| s.0.name == n.name && !s.1.is_found()))
        .map(mark)
        .collect();
    if !alone.is_empty() {
        separate(&mut out);
        out.push_str("Missing, without a goal:\n");
        list(&mut out, "", 0, alone.iter().map(String::as_str));
    }
    reasons(&mut out, seen);
    get(&mut out, &not_found(seen));
    out
}

/// Shows all the needs of some goals, and where they are.
pub fn status_of(goals: &[&Goal], seen: &[Seen]) -> String {
    let mut out = String::new();
    for goal in goals {
        let needs: Vec<_> = of(goal, seen, |s| s.0).collect();
        let found = needs.iter().filter(|s| s.1.is_found()).count();
        separate(&mut out);
        if found == needs.len() {
            _ = writeln!(out, "{}: ready", goal.name);
        } else {
            _ = writeln!(out, "{}: {found} of {}", goal.name, needs.len());
        }
        let name_width = width(needs.iter().map(|s| s.0.name.as_str()));
        for (need, state) in needs {
            let (word, text) = match state {
                State::Found(place) if *place == need.name => ("found", String::new()),
                State::Found(place) => ("found", place.clone()),
                // the whole path, and why if it can't be known
                State::Missing(text) if matches!(need.find, Some(Find::Path(_))) => {
                    ("missing", text.clone())
                }
                State::Missing(_) => ("missing", looked(need)),
                State::Unknown(_) => ("unknown", looked(need)),
            };
            let line = format!("  {word:7}  {:name_width$}  {text}", need.name);
            _ = writeln!(out, "{}", line.trim_end());
        }
    }
    reasons(&mut out, seen);
    get(&mut out, &not_found(seen));
    out
}

/* parts */

/// Why some needs couldn't be told, once each.
fn reasons(out: &mut String, seen: &[Seen]) {
    let mut reasons: Vec<&str> = Vec::new();
    for (_, state) in seen {
        if let State::Unknown(why) = state
            && !reasons.contains(&why.as_str())
        {
            reasons.push(why);
        }
    }
    if !reasons.is_empty() {
        separate(out);
        out.push_str("Unknown (?):\n");
        reasons.iter().for_each(|why| _ = writeln!(out, "  {why}"));
    }
}

/// How to get the needs: first the commands, and then the notes.
fn get(out: &mut String, needs: &[&Need]) {
    let commands = join(needs.iter().filter_map(|n| n.get()));
    if !commands.is_empty() {
        separate(out);
        out.push_str("To get them:\n");
        commands.iter().for_each(|line| _ = writeln!(out, "  {line}"));
    }
    let notes: Vec<_> = needs.iter().filter_map(|n| Some((&n.name, n.note.as_ref()?))).collect();
    if !notes.is_empty() {
        separate(out);
        out.push_str("Notes:\n");
        let name_width = width(notes.iter().map(|n| n.0.as_str()));
        notes.iter().for_each(|(name, note)| _ = writeln!(out, "  {name:name_width$}  {note}"));
    }
}

/// Joins the commands that can be one, which install several things by their names.
fn join(commands: impl Iterator<Item = String>) -> Vec<String> {
    const JOINED: [&str; 2] = ["sudo apt install ", "rustup target add "];
    // each line, with its start if it can take more names
    let mut lines: Vec<(&str, String)> = Vec::new();
    for command in commands {
        // only names: an option could change what's asked for the others
        let (start, names) = JOINED
            .iter()
            .filter_map(|start| Some((*start, command.strip_prefix(start)?)))
            .find(|(_, names)| {
                let plain = |c: char| c.is_ascii_alphanumeric() || "-_.+: ".contains(c);
                names.chars().all(plain) && !names.split(' ').any(|n| n.starts_with('-'))
            })
            .unwrap_or(("", ""));
        if let Some((_, line)) = lines.iter_mut().find(|l| !start.is_empty() && l.0 == start) {
            for name in names.split_whitespace() {
                if !line.split(' ').any(|n| n == name) {
                    line.push(' ');
                    line.push_str(name);
                }
            }
        } else if !lines.iter().any(|l| l.1 == command) {
            lines.push((start, command));
        }
    }
    // these have nothing quoted, so they can be continued in other lines
    let fold = |(start, line): (&str, String)| if start.is_empty() { line } else { fold(&line) };
    lines.into_iter().map(fold).collect()
}

/// Continues a long command in other lines, as the shell does.
fn fold(command: &str) -> String {
    let (mut out, mut column) = (String::new(), 2);
    for word in command.split(' ') {
        // leaving space for the ` \\` at the end
        if column > 2 && column + word.len() + 2 > WIDTH {
            out.push_str("\\\n    ");
            column = 4;
        }
        out.push_str(word);
        out.push(' ');
        column += word.len() + 1;
    }
    out.truncate(out.trim_end().len());
    out
}

/* helpers */

/// Writes names after a label, in as many lines as they need.
fn list<'a>(
    out: &mut String,
    label: &str,
    label_width: usize,
    names: impl Iterator<Item = &'a str>,
) {
    let start = if label_width == 0 { 2 } else { label_width + 4 };
    _ = write!(out, "  {label:width$}", width = start - 2);
    let mut column = start;
    let mut names = names.peekable();
    while let Some(name) = names.next() {
        let comma = names.peek().is_some() as usize;
        let len = name.chars().count() + comma;
        if column > start && column + 1 + len > WIDTH {
            _ = write!(out, "\n{:start$}", "");
            column = start;
        } else if column > start {
            out.push(' ');
            column += 1;
        }
        out.push_str(name);
        out.push_str(&","[..comma]);
        column += len;
    }
    out.truncate(out.trim_end().len());
    out.push('\n');
}

fn separate(out: &mut String) {
    if !out.is_empty() {
        out.push('\n');
    }
}
fn width<'a>(names: impl Iterator<Item = &'a str>) -> usize {
    names.map(|n| n.chars().count()).max().unwrap_or(0)
}
/// The needs of a goal, in its order.
fn of<'a, T>(
    goal: &'a Goal,
    all: &'a [T],
    need: impl Fn(&'a T) -> &'a Need,
) -> impl Iterator<Item = &'a T> {
    goal.needs.iter().filter_map(move |name| all.iter().find(|t| need(t).name == *name))
}
fn alone(config: &Config) -> impl Iterator<Item = &Need> {
    config.needs.iter().filter(|n| !config.goals.iter().any(|g| g.needs.contains(&n.name)))
}
fn not_found<'a>(seen: &[Seen<'a>]) -> Vec<&'a Need> {
    seen.iter().filter(|s| !s.1.is_found()).map(|s| s.0).collect()
}
/// The name of a need that wasn't found, marked if that couldn't be told.
fn mark((need, state): &Seen) -> String {
    let mark = if matches!(state, State::Unknown(_)) { "?" } else { "" };
    format!("{}{mark}", need.name)
}
/// What's looked for, without repeating the name of the need.
fn looked(need: &Need) -> String {
    match &need.find {
        None => "it doesn't say how to detect it".into(),
        Some(find) => {
            let (kind, value) = find.parts();
            if value == need.name { kind.into() } else { format!("{kind} {value}") }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_joined() {
        let commands = [
            "sudo apt install -t testing y",
            "sudo apt install cmake",
            "rustup target add a",
            "sudo apt install zip cmake",
            "cargo install x --locked",
            "rustup target add b",
            "cargo install x --locked",
        ];
        assert_eq!(
            join(commands.iter().map(|s| s.to_string())),
            [
                "sudo apt install -t testing y",
                "sudo apt install cmake zip",
                "rustup target add a b",
                "cargo install x --locked",
            ]
        );
    }
    #[test]
    fn commands_are_folded() {
        let long = "x".repeat(35);
        assert_eq!(fold(&format!("a {long} {long}")), format!("a {long} {long}"));
        let text = fold(&format!("a {long} {long} {long}"));
        assert_eq!(text, format!("a {long} {long} \\\n    {long}"));
    }
    #[test]
    fn lists_are_wrapped() {
        let mut out = String::new();
        let long = "x".repeat(40);
        list(&mut out, "ab", 3, ["one", &long, &long, "two"].into_iter());
        assert_eq!(out, format!("  ab   one, {long},\n       {long}, two\n"));
        assert!(out.lines().all(|line| line.len() <= WIDTH));
    }
}
