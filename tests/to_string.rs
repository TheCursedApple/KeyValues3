use std::{fs, path::Path};

use regex::Regex;

use kv3::{ObjectKey, Value, from_str, to_string};

#[test]
fn test_to_str() {
    let data = Path::new(file!()).parent().unwrap().join("data");

    let files = vec![
        Path::new("cs2/weapons.vdata"),
        Path::new("deadlock/abilities.vdata"),
        Path::new("deadlock/heroes.vdata"),
    ];

    for file in &files {
        let path = data.join(file);

        let old_str = fs::read_to_string(&path).unwrap();
        let value = from_str(&old_str).unwrap();
        let new_str = to_string(&value);

        // remove empty lines
        let regex = Regex::new(r"(?m)^$\n").unwrap();
        let old_str = regex.replace_all(&old_str, "").into_owned();
        let new_str = regex.replace_all(&new_str, "").into_owned();

        // remove trailing whitespaces
        let regex = Regex::new(r"(?m)\s+$").unwrap();
        let old_str = regex.replace_all(&old_str, "").into_owned();
        let new_str = regex.replace_all(&new_str, "").into_owned();

        // remove trailing zeros
        let regex = Regex::new(r"(?m)\.0+(?<comma>,)?$").unwrap();
        let old_str = regex.replace_all(&old_str, "$comma").into_owned();
        let new_str = regex.replace_all(&new_str, "$comma").into_owned();

        // remove trailing zeros
        let regex = Regex::new(r"(?m)(?<dot>\.)(?<digits>([0]*[1-9]+)*)0+(?<comma>,)?$").unwrap();
        let old_str = regex
            .replace_all(&old_str, "$dot$digits$comma")
            .into_owned();
        let new_str = regex
            .replace_all(&new_str, "$dot$digits$comma")
            .into_owned();

        assert_eq!(old_str, new_str);
    }
}

#[test]
fn test_multiline_string_formatting() {
    let value = Value::Object(vec![
        (
            ObjectKey::Identifier("first".to_string()),
            Value::MultilineString("line 1\nline 2".to_string()),
        ),
        (
            ObjectKey::Identifier("empty".to_string()),
            Value::MultilineString(String::new()),
        ),
        (
            ObjectKey::Identifier("arr".to_string()),
            Value::Array(vec![Value::MultilineString("item".to_string())]),
        ),
    ]);

    let formatted = to_string(&value);
    let expected = "{\n\tfirst = \"\"\"\nline 1\nline 2\n\"\"\"\n\tempty = \"\"\"\n\"\"\"\n\tarr =\n\t[\n\t\t\"\"\"\nitem\n\"\"\",\n\t]\n}\n";
    assert_eq!(formatted, expected);
    assert_eq!(from_str(&formatted).unwrap(), value);
}

#[test]
fn test_escaped_string_roundtrip() {
    let value = Value::Object(vec![(
        ObjectKey::String("key\"with\\escapes\n".to_string()),
        Value::String("line1\nline2\t\"quoted\"\\end".to_string()),
    )]);

    let formatted = to_string(&value);
    let expected = "{\n\t\"key\\\"with\\\\escapes\\n\" = \"line1\\nline2\\t\\\"quoted\\\"\\\\end\"\n}\n";
    assert_eq!(formatted, expected);
    assert_eq!(from_str(&formatted).unwrap(), value);
}
