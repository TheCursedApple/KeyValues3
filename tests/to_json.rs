#![cfg(feature = "json")]

use kv3::{from_str, to_json};
use serde_json::json;

#[test]
fn test_to_json() {
    let input = r#"<!-- kv3 encoding:text:version{e21c7f3c-8a33-41c5-9977-a76d3a32aa0d} format:generic:version{7412167c-06e9-4698-aff2-e63eb59037e7} -->
{
    escaped = "hello\n\"world\"\\path"
    flag_val = resource:"models/test.vmdl"
    arr = [1, true, null]
    multi = """
line 1
line 2
"""
}
"#;

    let value = from_str(input).unwrap();
    let json_val = to_json(&value);

    assert_eq!(
        json_val,
        json!({
            "escaped": "hello\n\"world\"\\path",
            "flag_val": {
                "flag": "resource",
                "value": "models/test.vmdl"
            },
            "arr": [1.0, true, null],
            "multi": "line 1\nline 2"
        })
    );
}
