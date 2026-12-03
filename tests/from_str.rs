use kv3::{Header, Metadata, ObjectKey, Value, from_str};

#[test]
fn test_from_str() {
    let str = r#"
{
    key_without_quotes = "value"
    "key_with_quotes" = "value"
    integer = 123
    float = 123.45
    bool_true = true
    bool_false = false
    null = null
    array = [1, 2, 3]
    object =
    {
        key = "value"
    }
    flag_resource = resource:"path/to/resource"
    flag_subclass = subclass:
    {
        key = "value"
    }
}
"#;
    let value_1 = from_str(str).unwrap();

    let value_2 = Value::Object(vec![
        (
            ObjectKey::Identifier("key_without_quotes".to_string()),
            Value::String("value".to_string()),
        ),
        (
            ObjectKey::String("key_with_quotes".to_string()),
            Value::String("value".to_string()),
        ),
        (
            ObjectKey::Identifier("integer".to_string()),
            Value::Number(123.),
        ),
        (
            ObjectKey::Identifier("float".to_string()),
            Value::Number(123.45),
        ),
        (
            ObjectKey::Identifier("bool_true".to_string()),
            Value::Bool(true),
        ),
        (
            ObjectKey::Identifier("bool_false".to_string()),
            Value::Bool(false),
        ),
        (ObjectKey::Identifier("null".to_string()), Value::Null),
        (
            ObjectKey::Identifier("array".to_string()),
            Value::Array(vec![
                Value::Number(1.),
                Value::Number(2.),
                Value::Number(3.),
            ]),
        ),
        (
            ObjectKey::Identifier("object".to_string()),
            Value::Object(vec![(
                ObjectKey::Identifier("key".to_string()),
                Value::String("value".to_string()),
            )]),
        ),
        (
            ObjectKey::Identifier("flag_resource".to_string()),
            Value::Flag(
                "resource".to_string(),
                Box::new(Value::String("path/to/resource".to_string())),
            ),
        ),
        (
            ObjectKey::Identifier("flag_subclass".to_string()),
            Value::Flag(
                "subclass".to_string(),
                Box::new(Value::Object(vec![(
                    ObjectKey::Identifier("key".to_string()),
                    Value::String("value".to_string()),
                )])),
            ),
        ),
    ]);

    assert_eq!(value_1, value_2);
}

#[test]
fn test_header() {
    let input = r#"<!-- kv3 encoding:text:version{e21c7f3c-8a33-41c5-9977-a76d3a32aa0d} format:generic:version{7412167c-06e9-4698-aff2-e63eb59037e7} -->
{
    key = "value"
}
"#;
    let parsed = from_str(input).unwrap();
    let expected = Value::File(
        Header(vec![
            Metadata {
                key: "encoding".to_string(),
                value: "text".to_string(),
                version: "e21c7f3c-8a33-41c5-9977-a76d3a32aa0d".to_string(),
            },
            Metadata {
                key: "format".to_string(),
                value: "generic".to_string(),
                version: "7412167c-06e9-4698-aff2-e63eb59037e7".to_string(),
            },
        ]),
        Box::new(Value::Object(vec![(
            ObjectKey::Identifier("key".to_string()),
            Value::String("value".to_string()),
        )])),
    );
    assert_eq!(parsed, expected);
}

#[test]
fn test_comments() {
    let input = r#"
// Leading single-line comment
/* Block comment
   spanning multiple lines */
{
    path = "dir//subdir/*not_a_comment*/" // inline comment
    arr = [
        1, /* inline block comment */
        2,
    ]
}
// trailing comment without newline"#;

    let parsed = from_str(input).unwrap();
    let expected = Value::Object(vec![
        (
            ObjectKey::Identifier("path".to_string()),
            Value::String("dir//subdir/*not_a_comment*/".to_string()),
        ),
        (
            ObjectKey::Identifier("arr".to_string()),
            Value::Array(vec![Value::Number(1.), Value::Number(2.)]),
        ),
    ]);
    assert_eq!(parsed, expected);
}

#[test]
fn test_escaped_strings_and_keys() {
    let input = r#"
{
    "key\nwith\"escapes" = "line1\nline2\t\"quoted\"\\\'\/\u0041"
}
"#;
    let parsed = from_str(input).unwrap();
    let expected = Value::Object(vec![(
        ObjectKey::String("key\nwith\"escapes".to_string()),
        Value::String("line1\nline2\t\"quoted\"\\'/A".to_string()),
    )]);
    assert_eq!(parsed, expected);
}

#[test]
fn test_multiline_strings() {
    let input = "{\n\tregular = \"\"\"\nline 1\nline 2\n\"\"\"\n\tempty = \"\"\"\n\"\"\"\n\tarr = [\n\t\t\"\"\"\nitem\n\"\"\",\n\t]\n}\n";
    let parsed = from_str(input).unwrap();
    let expected = Value::Object(vec![
        (
            ObjectKey::Identifier("regular".to_string()),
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
    assert_eq!(parsed, expected);
}

#[test]
fn test_utf8_bom() {
    let input = "\u{FEFF}{ key = \"value\" }";
    let parsed = from_str(input).unwrap();
    assert_eq!(
        parsed,
        Value::Object(vec![(
            ObjectKey::Identifier("key".to_string()),
            Value::String("value".to_string()),
        )])
    );
}

#[test]
fn test_dotted_keys_and_object_commas() {
    let input = r#"
{
    outdoor.rain = {
        type = "destinations.simple_2d",
        volume = 1.0,
    },
    bool.true = true,
}
"#;
    let parsed = from_str(input).unwrap();
    let expected = Value::Object(vec![
        (
            ObjectKey::Identifier("outdoor.rain".to_string()),
            Value::Object(vec![
                (
                    ObjectKey::Identifier("type".to_string()),
                    Value::String("destinations.simple_2d".to_string()),
                ),
                (
                    ObjectKey::Identifier("volume".to_string()),
                    Value::Number(1.0),
                ),
            ]),
        ),
        (
            ObjectKey::Identifier("bool.true".to_string()),
            Value::Bool(true),
        ),
    ]);
    assert_eq!(parsed, expected);
}

#[test]
fn test_scalar_root() {
    assert_eq!(
        from_str("\"hello\"").unwrap(),
        Value::String("hello".to_string())
    );
    assert_eq!(from_str("42").unwrap(), Value::Number(42.0));
    assert_eq!(from_str("null").unwrap(), Value::Null);
}

#[test]
fn test_invalid_inputs() {
    assert!(from_str("{ key = \"unterminated }").is_err());
    assert!(from_str("{ key = true_ish }").is_err());
    assert!(from_str("{ key = true.false }").is_err());
    assert!(from_str("{ key = null_value }").is_err());
    assert!(from_str("{ key = ").is_err());
}
