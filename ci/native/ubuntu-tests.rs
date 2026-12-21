#[test]
fn ubuntu_phases_require_the_expected_distribution_and_revision() {
    let version = "0.1.0~alpha.17-1~ubuntu24.04";
    let sums = packages("ubuntu", version);
    let new = Pair::read("ubuntu", version, &sums).unwrap();
    let log = format!("A18-SETUP\nA18-RUN trial install\nID=ubuntu\n{sums}Setting up vtium-terminfo ({version}) ...\nSetting up vtium ({version}) ...\nvtium 0.1.0-alpha.17\nenabled\nA18-PASS\n");
    let run = |text: &str| verify("ubuntu", "install", "trial", &new, &new, text);
    run(&log).unwrap();
    assert!(run(&log.replace("ID=ubuntu", "ID=debian")).is_err());
    assert!(run(&log.replace("24.04", "26.04")).is_err());
    assert!(Pair::read("debian", version, &sums).is_err());
    assert!(Pair::read(
        "ubuntu",
        "0.1.0~alpha.17-1",
        &packages("ubuntu", "0.1.0~alpha.17-1")
    )
    .is_err());
}
