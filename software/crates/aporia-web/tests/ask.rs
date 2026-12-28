//! What the page asks, and what it is told. The same engine as WebAssembly is compared with the program by `web/same.js`.

use aporia_store::Json;
use aporia_web::ask;

fn get(question: &str, more: &[(&str, &str)]) -> Json {
    let mut fields = vec![("ask", Json::text(question))];
    for (key, value) in more {
        let value = value.parse().map_or_else(|_| Json::text(*value), Json::Num);
        fields.push((key, value));
    }
    Json::parse(&ask(&Json::object(fields).to_compact())).unwrap()
}

const MODEL: &str = "model m {\n  # \u{1d4ae}\n  input \u{3b8} in [0, 2]\n  input n : count in [1, 3]\n  require \u{3b8} * n <= 5\n}\n";

fn word(json: &Json, key: &str) -> String {
    json.get(key)
        .and_then(Json::as_str)
        .unwrap_or_default()
        .to_string()
}

#[test]
fn a_rule_is_decided_and_its_place_is_counted_as_a_page_does() {
    let answer = get("prove", &[("text", MODEL), ("boxes", "200")]);
    let rule = &answer.get("rules").unwrap().as_array().unwrap()[0];
    assert_eq!(word(rule, "state"), "false");
    assert!(word(rule, "because").contains("theta = "), "{answer:?}");
    let units: Vec<u16> = MODEL.encode_utf16().collect();
    let place = |key: &str| usize::try_from(rule.get(key).and_then(Json::as_u64).unwrap()).unwrap();
    let line = String::from_utf16(&units[place("from")..place("to")]).unwrap();
    assert_eq!(line, "require \u{3b8} * n <= 5");
    // Each part has two numbers for each input and its verdict, and the shares are those of the parts.
    let parts = rule.get("parts").unwrap().as_array().unwrap();
    let broken = parts
        .iter()
        .filter_map(Json::as_array)
        .filter(|p| p[4].as_f64() == Some(-1.0));
    assert!(broken.count() > 0);
    assert!(parts.iter().all(|p| p.as_array().unwrap().len() == 5));
    let inputs = answer.get("inputs").unwrap().as_array().unwrap();
    assert_eq!(inputs[1].get("whole").and_then(Json::as_bool), Some(true));
    assert!(
        word(&answer, "words").contains("rule   theta*n <= 5"),
        "{answer:?}"
    );
}

#[test]
fn the_other_questions_have_an_answer() {
    let laws = get("laws", &[]);
    let laws = laws.as_array().unwrap();
    assert!(laws.len() > 150);
    let colours = get("colours", &[("text", "let a = 2 m/s # x")]);
    let colours: Vec<String> = colours
        .as_array()
        .unwrap()
        .iter()
        .map(Json::to_compact)
        .collect();
    assert_eq!(
        colours,
        [
            "[0,3,\"statement\"]",
            "[8,9,\"number\"]",
            "[10,11,\"unit\"]",
            "[12,13,\"unit\"]",
            "[14,17,\"comment\"]"
        ]
    );
    assert!(
        word(&get("hover", &[("text", MODEL), ("at", "25")]), "words").contains("A plain number.")
    );
    assert_eq!(
        get("messages", &[("text", MODEL)]).as_array(),
        Some(&[][..])
    );
    let wrong = get("messages", &[("text", "model m {\n  let a = b\n}")]);
    assert_eq!(word(&wrong.as_array().unwrap()[0], "kind"), "error");
    let text = get("format", &[("text", "model m{\nlet a=1\n}")]);
    assert_eq!(text.as_str(), Some("model m {\n  let a = 1\n}\n"));
    assert!(
        get("examine", &[("text", MODEL)])
            .as_str()
            .unwrap()
            .contains("for every theta")
    );
    let proven = MODEL.replace("<= 5", "<= 6");
    assert!(
        get("certificate", &[("text", &proven)])
            .as_str()
            .unwrap()
            .contains("\"model\"")
    );
    assert!(
        get("lean", &[("text", &proven)])
            .as_str()
            .unwrap()
            .contains("theorem")
    );
    let offers = get("offers", &[("text", MODEL), ("at", "24")]);
    assert_ne!(offers.as_array(), Some(&[][..]));
}

#[test]
fn nonsense_is_an_error_and_no_panic() {
    for question in [
        "",
        "[]",
        "{}",
        "{\"ask\":7}",
        "{\"ask\":\"prove\"}",
        "{\"ask\":\"prove\",\"text\":\"model\"}",
    ] {
        assert!(
            !word(&Json::parse(&ask(question)).unwrap(), "error").is_empty(),
            "{question}"
        );
    }
    for what in ["colours", "messages", "hover", "offers"] {
        for text in [
            "",
            "\u{1d4ae}",
            "\"",
            "/*",
            "use",
            "model m { use \"../a.ap\" }",
            "# a\r\n\r",
        ] {
            for at in ["0", "1", "99", "-3"] {
                let _ = get(what, &[("text", text), ("at", at)]);
            }
        }
    }
}
