use std::process::Command;

#[test]
#[ignore = "отдельный запуск пяти мутаций ВМ, нужны Bash, Git и GNU timeout"]
fn detects_all_five_vm_mutations() {
    let output = Command::new("bash")
        .arg("scripts/mutations.sh")
        .output()
        .unwrap();
    let summary = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "{summary}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(summary.contains("Обнаружено 5 из 5"), "{summary}");
}
