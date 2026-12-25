//! Sizes with decimals that name a whole number of bytes, against integer arithmetic.
use bytesize::ByteSize;

struct Tally {
    cases: usize,
    wrong: Vec<String>,
}

impl Tally {
    fn expect(&mut self, text: &str, wanted: Option<u64>) {
        self.cases += 1;
        if text.parse::<ByteSize>().ok().map(|size| size.0) != wanted {
            self.wrong.push(format!("\"{text}\""));
        }
    }
}

fn main() {
    let mut tally = Tally { cases: 0, wrong: Vec::new() };
    for thousandths in 1..10_000_u64 {
        let (whole, part) = (thousandths / 1000, thousandths % 1000);
        tally.expect(&format!("{whole}.{part:03} KB"), Some(thousandths));
        tally.expect(&format!("{whole}.{part:03} MB"), Some(thousandths * 1000));
        tally.expect(&format!("{whole}.{part:03}GB"), Some(thousandths * 1_000_000));
    }
    for (text, wanted) in [
        ("0", 0),
        ("500", 500),
        ("1 KB", 1000),
        ("1 KiB", 1024),
        ("1.5 KiB", 1536),
        ("0.25 MiB", 262_144),
        ("  7 B ", 7),
        ("9007199254740993B", 9_007_199_254_740_993),
        ("3 tib", 3 << 40),
    ] {
        tally.expect(text, Some(wanted));
    }
    for text in ["", "KB", "abc", "1.5 XB", "1.2.3 KB", "-1 KB"] {
        tally.expect(text, None);
    }
    println!("{{\"cases\": {}, \"wrong\": [{}]}}", tally.cases, tally.wrong.join(", "));
}
