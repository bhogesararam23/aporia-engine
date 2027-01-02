use aporia_proof::recognise::{Constant, Found, constant_digits, recognise};

fn with(names: &str) -> Vec<Constant> {
    names
        .split(',')
        .map(|n| Constant::named(n).expect(n))
        .collect()
}

fn found(number: &str, names: &str) -> Option<Found> {
    recognise(number, &with(names), 2, 2).expect(number)
}

fn said(number: &str, names: &str) -> String {
    found(number, names)
        .unwrap_or_else(|| panic!("nothing for {number}"))
        .text
}

#[test]
fn constants_are_what_they_are_to_sixty_places() {
    // Read from the OEIS: A000796, A001113, A002162, A002117, A001620, A006752, A002193.
    for (name, digits) in [
        (
            "pi",
            "3.141592653589793238462643383279502884197169399375105820974944",
        ),
        (
            "e",
            "2.718281828459045235360287471352662497757247093699959574966967",
        ),
        (
            "log2",
            "0.693147180559945309417232121458176568075500134360255254120680",
        ),
        (
            "zeta3",
            "1.202056903159594285399738161511449990764986292340498881792271",
        ),
        (
            "gamma",
            "0.577215664901532860606512090082402431042159335939923598805767",
        ),
        (
            "catalan",
            "0.915965594177219015054603514932384110774149374281672134266498",
        ),
        (
            "sqrt2",
            "1.414213562373095048801688724209698078569671875376948073176679",
        ),
    ] {
        let mine = constant_digits(&with(name)[0], 60);
        // The last place may be rounded the other way.
        assert_eq!(
            mine[..digits.len() - 1],
            digits[..digits.len() - 1],
            "{name}"
        );
    }
}

#[test]
fn the_constants_of_the_catalogue_s_series_are_recognised() {
    assert_eq!(said("1.6449340668482264365", "pi,e,log2"), "pi^2 / 6");
    assert_eq!(said("0.78539816339744830962", "pi"), "pi / 4");
    assert_eq!(said("3.1415926535897932385", "pi,e"), "pi");
    assert_eq!(said("0.57721566490153286061", "pi,gamma"), "gamma");
}

#[test]
fn sums_quotients_and_reciprocals() {
    assert_eq!(said("0.69314718055994530942", "log2,pi"), "log2");
    assert_eq!(said("0.60792710185402662866", "pi"), "6 / pi^2");
    assert_eq!(said("2.9348022005446793094", "pi"), "(-4 + pi^2) / 2");
    assert_eq!(said("0.14285714285714285714", "pi"), "1 / 7");
    assert_eq!(said("-1.2337005501361698274", "pi"), "-pi^2 / 8");
    assert_eq!(said("1.6180339887498948482", "phi,pi"), "phi");
}

#[test]
fn how_surprising_it_is_is_said() {
    let f = found("1.6449340668482264365", "pi").unwrap();
    assert_eq!(f.digits, 20);
    // Four coefficients none larger than 6: 13^4 relations.
    assert!((f.used - 4.0 * 13_f64.log10()).abs() < 1e-9, "{}", f.used);
    assert!(f.left > 12.0, "{}", f.left);
    assert!(f.tried >= 2);
}

#[test]
fn too_few_digits_say_nothing() {
    assert!(found("1.644934", "pi,e,log2").is_none());
    assert!(recognise("1.6449", &with("pi"), 2, 2).is_err());
    assert!(recognise("1", &with("pi"), 2, 2).is_err());
    assert!(recognise("one and a half", &with("pi"), 2, 2).is_err());
}

#[test]
fn a_number_made_up_is_not_recognised() {
    let constants = with("pi,e,log2");
    let mut state = 11_u64;
    for _ in 0..1000 {
        let mut number = String::from("1.");
        for _ in 0..19 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            number.push(char::from(b'0' + ((state >> 33) % 10) as u8));
        }
        let answer = recognise(&number, &constants, 2, 2).unwrap();
        assert!(answer.is_none(), "{number} = {}", answer.unwrap().text);
    }
}
