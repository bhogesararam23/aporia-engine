//! What is said about a rule that is not proven: why, and what would help (#281).

use aporia_cli::prove::command;
use aporia_store::Json;

/// The words of `aporia prove` for a model, and the same for a program.
fn prove(name: &str, body: &str, more: &[&str]) -> (i32, String, Json) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("why");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.ap"));
    std::fs::write(&path, format!("model m \"\" {{\n{body}\n}}\n")).unwrap();
    let mut words = vec![path.display().to_string()];
    words.extend(more.iter().map(|w| (*w).to_string()));
    let run = |words: &[String]| {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = command(words, &mut out, &mut err).code();
        let text = String::from_utf8(out).unwrap() + &String::from_utf8(err).unwrap();
        (exit, text)
    };
    let (exit, text) = run(&words);
    words.push("--json".to_string());
    let json = Json::parse(&run(&words).1).unwrap_or(Json::Null);
    (exit, text, json)
}

fn kind(json: &Json) -> String {
    let rules = json.get("rules").and_then(Json::as_array).unwrap();
    let open = rules
        .iter()
        .find(|r| r.get("everywhere").and_then(Json::as_bool) == Some(false))
        .unwrap();
    let said = open.get("explanation").unwrap();
    said.get("kind").and_then(Json::as_str).unwrap().to_string()
}

/// The kind, the model, the words of the command, its exit status, and a part of `why` and of `next`.
type Case = (
    &'static str,
    String,
    &'static [&'static str],
    i32,
    &'static str,
    &'static str,
);

#[test]
fn every_reason_has_its_own_words_and_its_own_advice() {
    let square = "input x in [0, 3]\ninput y in [0, 3]";
    let real = &["--reading", "real"][..];
    let cases: [Case; 9] = [
        (
            "false",
            "input x in [0, 3]\nrequire x * x <= 5".into(),
            real,
            1,
            "it is false for example at x = 2.75",
            "For x in [0, 2.2] it is proven",
        ),
        // No box is broken as a whole, and one number is.
        (
            "false",
            "input x in [-1, 1]\nrequire abs(x) > 0".into(),
            real,
            1,
            "it is false at x = 0, although not for everything around it",
            "`require x != 0 implies` before the rule",
        ),
        // 2 is reached, and 1.9999 was "undecided" until points were tried.
        (
            "false",
            "input x in [0, 6]\ninput y in [0, 6]\ninput z in [0, 6]\n\
             require sin(x * y) * cos(y * z) - sin(z * x) <= 1.9999"
                .into(),
            real,
            1,
            "it is false at x = ",
            "it is proven as it stands",
        ),
        (
            "undefined",
            format!("{square}\nlet z = sqrt(x - y)\nrequire z >= 0"),
            real,
            1,
            "`sqrt(x - y)` has no value at x = ",
            "`assume x - y >= 0`",
        ),
        (
            "undefined",
            "input x in [-1, 1]\nrequire 1 / x != 3".into(),
            real,
            1,
            "`1 / x` has no value at x = 0 (line 3)",
            "`x != 0 implies` before the rule",
        ),
        (
            "meets",
            format!("{square}\nrequire exp(x) + exp(y) >= 2 * exp((x + y) / 2)"),
            real,
            9,
            "the two sides are the same at x = ",
            "such as a square",
        ),
        (
            "meets",
            "input x in [-3, 3]\nrequire cos(x) >= 1 - x * x / 2".into(),
            real,
            9,
            "the two sides are the same at x = 0 (both are 1)",
            "such as a square",
        ),
        (
            "wide",
            // It is `sin(x - y)`, and written so it is proven at once.
            "input x in [0, 2]\ninput y in [0, 2]\n\
             let p = sin(x) * cos(y) - cos(x) * sin(y)\nrequire p <= 1.1"
                .into(),
            &["--reading", "real", "--boxes", "5"],
            9,
            "`sin(x) * cos(y) - cos(x) * sin(y)` (line 4) come out",
            "with `x` and `y` in fewer places",
        ),
        (
            "boxes",
            "input x in [0, 6]\nrequire sin(x) + cos(x) <= 1.42".into(),
            &["--reading", "real", "--boxes", "3"],
            9,
            "the search ended after 3 boxes",
            "`--boxes 30`",
        ),
    ];
    for (n, (wanted, body, words, exit, because, next)) in cases.into_iter().enumerate() {
        let (code, text, json) = prove(&format!("case{n}"), &body, words);
        assert_eq!(kind(&json), wanted, "{text}");
        assert_eq!(code, exit, "{text}");
        let line = |word: &str| text.lines().find(|l| l.starts_with(word)).unwrap_or("");
        assert!(line("why ").contains(because), "{because}\n{text}");
        assert!(line("next ").contains(next), "{next}\n{text}");
    }
}

#[test]
fn what_the_machine_cannot_tell_apart_is_said_to_be_rounding() {
    let body = "input x in [1, 5]\ninput y in [1, 5]\n\
                require ln(1 + x * x - x * x + sin(x * y) * sin(x * y)) >= 0";
    let (code, text, json) = prove("rounding", body, &[]);
    assert_eq!(code, 9, "{text}");
    assert_eq!(kind(&json), "rounding", "{text}");
    assert!(text.contains("why    as binary64 calculates, "), "{text}");
}

#[test]
fn the_advice_is_true() {
    // Each time what is advised is done, and then the rule is proven.
    let before_and_after = [
        (
            "input x in [0, 3]\nrequire x * x <= 5",
            "[0, 3]",
            "[0, 2.2]",
        ),
        (
            "input x in [-1, 1]\nrequire abs(x) > 0",
            "require",
            "require x != 0 implies",
        ),
        (
            "input x in [0, 3]\ninput y in [0, 3]\nrequire sqrt(x - y) >= 0",
            "require",
            "assume x - y >= 0\nrequire",
        ),
        (
            "input x in [1, 2]\ninput y in [1, 2]\nlet p = (x - y) * (x + y) - x * x + y * y\n\
             require p <= sin(x * y) * 0.001",
            "x in [1, 2]",
            "x in [1, 1.57]",
        ),
    ];
    for (n, (body, from, to)) in before_and_after.into_iter().enumerate() {
        let real = ["--reading", "real"];
        let (code, text, _) = prove(&format!("before{n}"), body, &real);
        assert_eq!(code, 1, "{text}");
        let advised = to.replace("\nrequire", "");
        assert!(
            text.contains(&advised),
            "{advised} is not what is said: {text}"
        );
        let after = body.replacen(from, to, 1);
        let (code, text, _) = prove(&format!("after{n}"), &after, &real);
        assert_eq!(code, 0, "{after}\n{text}");
    }
}

#[test]
fn an_equality_survives_its_rounding() {
    // Two sides that are the same in the real numbers, and that the machine gets to by different ways.
    let body = "input x in [0.1, 10]\nrequire (x + 1) - 1 == x";
    let (code, text, _) = prove("equality", body, &[]);
    assert_eq!(code, 0, "{text}");
    // Not when it is off by more than what `==` lets pass.
    let body = "input x in [0.1, 10]\nrequire (x + 1000000000) - 1000000000 == x";
    let (code, text, _) = prove("inequality", body, &[]);
    assert_ne!(code, 0, "{text}");
}

#[test]
fn a_sentence_before_a_rule_is_told_where_it_goes() {
    let (code, text, _) = prove("sentence", "input x in [0, 1]\nrequire \"r\" x > 0", &[]);
    assert_eq!(code, 3, "{text}");
    assert!(
        text.contains("a sentence about a rule comes after it"),
        "{text}"
    );
}
