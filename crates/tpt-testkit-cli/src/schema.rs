//! Checks that the JSON the CLI prints matches the schemas in `schemas/`.
//!
//! The validator covers the keywords those schemas use: `type`, `enum`, `required`, `properties`,
//! `items`, `minimum`, `maximum`, `minLength` and `maxLength`. It runs only in tests, so the CLI
//! itself has no extra dependency.

#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use crate::compare::{self, Thresholds};
use crate::conformance;
use crate::crash;
use crate::summary::{Entry, Summary};

const BENCH_SUMMARY: &str = include_str!("../../../schemas/bench-summary.schema.json");
const BENCH_COMPARE: &str = include_str!("../../../schemas/bench-compare.schema.json");
const CRASH_REPORT: &str = include_str!("../../../schemas/crash-report.schema.json");
const CONFORMANCE_RESULT: &str = include_str!("../../../schemas/conformance-result.schema.json");
const CONFORMANCE_REPORT: &str = include_str!("../../../schemas/conformance-report.schema.json");
const CRASH_HARVEST: &str = include_str!("../../../schemas/crash-harvest.schema.json");

fn validate(schema_text: &str, value: &Value) -> Vec<String> {
    let schema: Value = serde_json::from_str(schema_text).expect("schema is valid JSON");
    let mut errors = Vec::new();
    check(&schema, value, "$", &mut errors);
    errors
}

fn type_matches(name: &str, value: &Value) -> bool {
    match name {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "number" => value.is_number(),
        "integer" => value.is_i64() || value.is_u64(),
        "boolean" => value.is_boolean(),
        "null" => value.is_null(),
        _ => false,
    }
}

fn check(schema: &Value, value: &Value, path: &str, errors: &mut Vec<String>) {
    if let Some(types) = schema.get("type") {
        let allowed: Vec<&str> = match types {
            Value::String(one) => vec![one.as_str()],
            Value::Array(many) => many.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        if !allowed.iter().any(|t| type_matches(t, value)) {
            errors.push(format!("{path}: expected type {allowed:?}, got {value}"));
            return;
        }
    }
    if let Some(options) = schema.get("enum").and_then(Value::as_array)
        && !options.contains(value)
    {
        errors.push(format!("{path}: {value} is not one of {options:?}"));
    }
    if let Some(number) = value.as_f64() {
        if let Some(min) = schema.get("minimum").and_then(Value::as_f64)
            && number < min
        {
            errors.push(format!("{path}: {number} is below {min}"));
        }
        if let Some(max) = schema.get("maximum").and_then(Value::as_f64)
            && number > max
        {
            errors.push(format!("{path}: {number} is above {max}"));
        }
    }
    if let Some(text) = value.as_str() {
        let length = text.chars().count() as u64;
        if let Some(min) = schema.get("minLength").and_then(Value::as_u64)
            && length < min
        {
            errors.push(format!("{path}: shorter than {min} characters"));
        }
        if let Some(max) = schema.get("maxLength").and_then(Value::as_u64)
            && length > max
        {
            errors.push(format!("{path}: longer than {max} characters"));
        }
    }
    if let Some(object) = value.as_object() {
        for name in schema
            .get("required")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if !object.contains_key(name) {
                errors.push(format!("{path}: missing required property {name:?}"));
            }
        }
        if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
            for (name, sub_schema) in properties {
                if let Some(sub_value) = object.get(name) {
                    check(sub_schema, sub_value, &format!("{path}.{name}"), errors);
                }
            }
        }
    }
    if let (Some(items), Some(array)) = (schema.get("items"), value.as_array()) {
        for (index, item) in array.iter().enumerate() {
            check(items, item, &format!("{path}[{index}]"), errors);
        }
    }
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tpt-schema-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn assert_valid(schema: &str, value: &Value) {
    let errors = validate(schema, value);
    assert!(errors.is_empty(), "{errors:#?}\n{value:#}");
}

#[test]
fn validator_catches_the_mistakes_it_should() {
    let schema =
        r#"{"type":"object","required":["a"],"properties":{"a":{"type":"integer","minimum":1}}}"#;
    assert!(validate(schema, &serde_json::json!({"a": 2})).is_empty());
    assert_eq!(validate(schema, &serde_json::json!({})).len(), 1);
    assert_eq!(validate(schema, &serde_json::json!({"a": 0})).len(), 1);
    assert_eq!(validate(schema, &serde_json::json!({"a": 1.5})).len(), 1);
}

#[test]
fn bench_summary_output_matches_its_schema() {
    let summary = Summary::new(vec![Entry {
        name: "parse/json/small".to_owned(),
        mean_ns: 895.8,
        std_dev_ns: 27.1,
    }]);
    let value: Value = serde_json::from_str(&summary.to_json()).unwrap();
    assert_valid(BENCH_SUMMARY, &value);
}

#[test]
fn bench_compare_output_matches_its_schema() {
    let entry = |name: &str, mean_ns: f64| Entry {
        name: name.to_owned(),
        mean_ns,
        std_dev_ns: 1.0,
    };
    let base = Summary::new(vec![entry("a/b/c", 100.0), entry("gone/x/y", 10.0)]);
    let current = Summary::new(vec![entry("a/b/c", 300.0), entry("new/x/y", 5.0)]);
    let report = compare::compare(&base, &current, Thresholds::default());
    assert_valid(BENCH_COMPARE, &compare::to_json(&report));
}

#[test]
fn crash_dedup_output_matches_its_schema() {
    let dir = scratch("crash");
    let report = dir.join("report.json");
    fs::write(
        &report,
        r#"{"schema":1,"crashes":[{"message":"index 3 bad","input_hex":"0a0b"},{"message":"index 9 bad","input_hex":"ff"}]}"#,
    )
    .unwrap();
    let outcome = crash::dedup(&report, None).unwrap();
    let value = serde_json::to_value(&outcome).unwrap();
    assert_valid(CRASH_REPORT, &value);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn conformance_input_and_output_match_their_schemas() {
    let dir = scratch("conformance");
    let path = dir.join("result.json");
    let result = r#"{"schema":1,"repo":"tpt-doc","suite":"ubl","passed":9,"failed":1,"skipped":0}"#;
    fs::write(&path, result).unwrap();
    assert_valid(CONFORMANCE_RESULT, &serde_json::from_str(result).unwrap());
    let bench = dir.join("summary.json");
    fs::write(
        &bench,
        r#"{"schema":1,"benchmarks":[{"name":"parse/json/small","mean_ns":895.8,"std_dev_ns":27.1}]}"#,
    )
    .unwrap();
    let report = conformance::build(&[path], &[("tpt-doc".to_owned(), bench)]).unwrap();
    assert_valid(CONFORMANCE_REPORT, &serde_json::to_value(&report).unwrap());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn crash_harvest_output_matches_its_schema() {
    let dir = scratch("harvest");
    let report = dir.join("report.json");
    fs::write(
        &report,
        r#"{"schema":1,"crashes":[{"message":"index 3 bad","input_hex":"0a0b"}]}"#,
    )
    .unwrap();
    let out = dir.join("regressions");
    let harvest = crash::harvest(&report, &out, None).unwrap();
    assert_valid(CRASH_HARVEST, &serde_json::to_value(&harvest).unwrap());
    fs::remove_dir_all(&dir).unwrap();
}
