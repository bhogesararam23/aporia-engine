//! `aporia prove --certificate`: another program, in another language, sees the same.

use std::path::{Path, PathBuf};
use std::process::Command;

fn software() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn python() -> Option<&'static str> {
    ["python3", "python"].into_iter().find(|name| {
        Command::new(name)
            .args(["-c", "import sys; sys.exit(sys.version_info < (3, 9))"])
            .output()
            .is_ok_and(|out| out.status.success())
    })
}

/// A folder that is gone when the test is over.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("aporia-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn prove(model: &Path, certificate: &Path, more: &[&str]) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_aporia"))
        .arg("prove")
        .arg(model)
        .args(["--reading", "real", "--boxes", "500", "--certificate"])
        .arg(certificate)
        .args(more)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    (out.status.code(), said)
}

fn check(python: &str, certificate: &Path, model: &Path) -> (Option<i32>, String) {
    let out = Command::new(python)
        .arg(software().join("checker/aporia_check.py"))
        .args([certificate, model])
        .output()
        .unwrap();
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code(), said)
}

/// One law for each way to show something. All of them are checked by `scripts/check-proofs.py`, in CI.
const LAWS: [&str; 11] = [
    "number-theory/fermat-little-theorem",
    "number-theory/gauss-sum",
    "inequalities/bernoulli-inequality",
    "inequalities/young-inequality",
    "inequalities/inequality-of-means",
    "information-theory/binary-entropy",
    "numerical-analysis/forward-euler-stability",
    "gravitation/kepler-equation",
    "geometry/platonic-solids",
    "game-theory/repeated-prisoners-dilemma",
    "numerical-analysis/euler-method-error",
];

#[test]
fn a_second_program_accepts_the_proofs() {
    let Some(python) = python() else {
        eprintln!("no Python 3.9 here, so the certificates were not checked");
        return;
    };
    let folder = Folder::new("certificates");
    for law in LAWS {
        let model = software().join("domains").join(format!("{law}.ap"));
        let certificate = folder.0.join(format!("{}.json", law.replace('/', "-")));
        let (_, said) = prove(&model, &certificate, &[]);
        assert!(certificate.exists(), "{law}: {said}");
        let (code, said) = check(python, &certificate, &model);
        assert_eq!(code, Some(0), "{law}: {said}");
        assert!(
            said.contains("SHOWN") && said.ends_with("accepted\n") || cfg!(windows),
            "{said}"
        );
        // The same proof is none of another text, not even of one that is only written differently.
        let other = folder.0.join("other.ap");
        let text = std::fs::read_to_string(&model).unwrap();
        std::fs::write(&other, text + "# more\n").unwrap();
        assert_eq!(check(python, &certificate, &other).0, Some(1), "{law}");
    }
    let damaged = Command::new(python)
        .arg(software().join("checker/damage.py"))
        .arg(&folder.0)
        .arg("40")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&damaged.stdout);
    assert!(said.starts_with("40 of 40"), "{said}");
    assert_eq!(said.matches('\'').count(), 2 * 8, "all eight kinds: {said}");
}

#[test]
fn the_checker_passes_its_own_tests() {
    let Some(python) = python() else {
        return;
    };
    let out = Command::new(python)
        .arg("test_checker.py")
        .current_dir(software().join("checker"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_certificate_is_a_new_file_about_real_numbers() {
    let folder = Folder::new("certificate-file");
    let model = software().join("domains/number-theory/gauss-sum.ap");
    let file = folder.0.join("proof.json");
    assert_eq!(prove(&model, &file, &[]).0, Some(0));
    let first = std::fs::read(&file).unwrap();
    let (code, said) = prove(&model, &file, &[]);
    assert_eq!(code, Some(3), "{said}");
    assert!(said.contains("was not written"), "{said}");
    assert_eq!(
        std::fs::read(&file).unwrap(),
        first,
        "what was there is untouched"
    );
    let other = folder.0.join("other.json");
    let (code, said) = prove(&model, &other, &["--reading", "binary64"]);
    assert_eq!(code, Some(2), "{said}");
    assert!(said.contains("about the real numbers") && !other.exists());
}
