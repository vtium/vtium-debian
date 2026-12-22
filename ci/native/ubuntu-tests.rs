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

#[test]
fn noble_login_keeps_its_command_and_the_shells_terminal() {
    let run = |suite: &str, text: &str| {
        let p = pair("ubuntu", &format!("0.1.0~alpha.18-1~ubuntu{suite}"));
        verify("ubuntu", "login", "trial", &p, &p, text)
    };
    let login = format!(
        "A18-SETUP\nA18-RUN trial login\nID=ubuntu\nvtium@tty3.service loaded active running\nA18-READY\n{LOGIN}A18-SHELL\nA18-PASS\n"
    );
    let noble = login.replace("? login -- tester", "pts/0 /bin/login -p");
    run("24.04", &noble).unwrap();
    run("26.04", &login).unwrap();
    assert!(run("26.04", &noble).is_err());
    for (before, after) in [
        ("pts/0 /bin/login", "pts/1 /bin/login"),
        ("109 101", "109 100"),
        ("tester 111 109", "tester 111 110"),
        ("tester 111", "guest 111"),
        ("/bin/login -p", "/bin/login -f tester"),
        ("root 109", "tester 109"),
    ] {
        assert!(run("24.04", &noble.replace(before, after)).is_err());
    }
}
