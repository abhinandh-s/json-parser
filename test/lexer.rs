
#[test]
fn test_json_tokenizer() {
    let input = r#"{"key": [123, false, null, \"value\"]}"#;
    let tokens = tokenize(input);
    assert_eq!(tokens.len(), 13);
    assert_eq!(tokens[0].token, Token::CurlyOpen);
    assert_eq!(tokens[1].token, Token::String("key"));
    assert_eq!(tokens[2].token, Token::Colon);
    assert_eq!(tokens[3].token, Token::SquareOpen);
    assert_eq!(tokens[4].token, Token::Number("123"));
    assert_eq!(tokens[5].token, Token::Comma);
    assert_eq!(tokens[6].token, Token::Bool(false));
    assert_eq!(tokens[7].token, Token::Comma);
    assert_eq!(tokens[8].token, Token::Null);
    assert_eq!(tokens[9].token, Token::Comma);
    assert_eq!(tokens[10].token, Token::String("value"));
    assert_eq!(tokens[11].token, Token::SquareClose);
    assert_eq!(tokens[12].token, Token::CurlyClose);

    for t in &tokens {
        std::println!("{t:?}");
    }

    let json = parse(&tokens);
    match json {
        JsonValue::Object(fields) => {
            assert_eq!(fields[0].0, "key");
            match &fields[0].1 {
                JsonValue::Array(items) => {
                    assert_eq!(items.len(), 4);
                }
                _ => panic!("expected array"),
            }
        }
        _ => panic!("expected object"),
    }
}
