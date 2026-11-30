//! The signature documented in `functions.toml` must match what each function
//! accepts.
//!
//! For every registered function, build a call from its documented signature,
//! with a sample value of each documented type in the documented order, and
//! evaluate it. Domain errors (an invalid regex, an unparseable date) are
//! fine; an argument type or argument count error means the metadata and the
//! implementation disagree.
#![cfg(feature = "extensions")]

use jpx_core::{FunctionRegistry, Runtime};
use serde_json::Value;

/// Split a signature's argument list on commas outside brackets, so
/// `array[[string, string]]` stays one argument.
fn split_arguments(list: &str) -> Vec<String> {
    let mut arguments = Vec::new();
    let mut depth = 0;
    let mut current = String::new();
    for ch in list.chars() {
        match ch {
            '[' => depth += 1,
            ']' => depth -= 1,
            ',' if depth == 0 => {
                arguments.push(current.trim().to_string());
                current.clear();
                continue;
            }
            _ => {}
        }
        current.push(ch);
    }
    if !current.trim().is_empty() {
        arguments.push(current.trim().to_string());
    }
    arguments
}

/// A sample value, as JMESPath, for the first type in a documented argument
/// such as `string?`, `number|string`, `any...`, or `array[number]`.
fn sample(argument: &str) -> Option<&'static str> {
    let kind = argument
        .trim_end_matches('?')
        .trim_start_matches("...")
        .trim_end_matches("...")
        .split('|')
        .next()?
        .trim();
    Some(match kind {
        "string" => "`\"a\"`",
        "number" => "`1`",
        "boolean" => "`true`",
        "null" => "`null`",
        "any" => "`\"a\"`",
        "array" => "`[]`",
        "object" => "`{}`",
        "expression" | "expref" => "&@",
        "array[number]" => "`[1]`",
        "array[string]" => "`[\"a\"]`",
        "array[[string, string]]" => "`[[\"a\", \"asc\"]]`",
        _ => return None,
    })
}

fn argument_samples(signature: &str) -> Result<Vec<&'static str>, String> {
    let list = signature
        .split("->")
        .next()
        .ok_or_else(|| "no '->'".to_string())?
        .trim();
    // `number[, number]` documents an optional trailing argument.
    let list = list.replace("[, number]", ", number?");
    split_arguments(&list)
        .iter()
        .map(|argument| sample(argument).ok_or_else(|| format!("unknown type {argument:?}")))
        .collect()
}

fn signature_mismatch(message: &str) -> bool {
    message.contains("Invalid type at position")
        || message.contains("Not enough arguments")
        || message.contains("Too many arguments")
}

#[test]
fn documented_signatures_match_implementations() {
    let mut runtime = Runtime::new();
    runtime.register_builtin_functions();
    let mut registry = FunctionRegistry::new();
    registry.register_all();
    registry.apply(&mut runtime);

    let mut checked = 0;
    let mut problems = Vec::new();
    for info in registry.functions() {
        if runtime.get_function(info.name).is_none() {
            continue;
        }
        let samples = match argument_samples(info.signature) {
            Ok(samples) => samples,
            Err(error) => {
                problems.push(format!(
                    "{}: cannot read signature {:?}: {error}",
                    info.name, info.signature
                ));
                continue;
            }
        };
        let call = format!("{}({})", info.name, samples.join(", "));
        let expression = runtime
            .compile(&call)
            .unwrap_or_else(|e| panic!("{call} does not compile: {e}"));
        checked += 1;
        if let Err(error) = expression.search(&Value::Null) {
            let message = error.to_string();
            if signature_mismatch(&message) {
                problems.push(format!(
                    "{}: documented as {:?}, but {call} fails: {message}",
                    info.name, info.signature
                ));
            }
        }
    }

    assert!(checked > 400, "only {checked} functions checked");
    assert!(
        problems.is_empty(),
        "{} function signatures disagree with their implementations:\n{}",
        problems.len(),
        problems.join("\n")
    );
}

#[test]
fn split_arguments_respects_brackets() {
    assert_eq!(
        split_arguments("array, array[[string, string]]"),
        ["array", "array[[string, string]]"]
    );
    assert_eq!(split_arguments(""), Vec::<String>::new());
}
