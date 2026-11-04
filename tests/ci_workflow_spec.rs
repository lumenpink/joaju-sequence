//! Specification test for CI workflow in joaju-sequence.

#[test]
fn test_ci_workflow_uses_gost_cross_container() {
    let ci_yaml = std::fs::read_to_string(".forgejo/workflows/ci.yml").expect("ci.yml must exist");
    assert!(
        ci_yaml.contains("gambi.2lp.in/lumen/gost-ci-cross:latest"),
        "CI workflow must use container gambi.2lp.in/lumen/gost-ci-cross:latest"
    );
    assert!(
        ci_yaml.contains("ubuntu-latest"),
        "CI workflow must run on ubuntu-latest runner"
    );
    assert!(
        ci_yaml.contains("sparse+https://gambi.2lp.in/api/packages/lumen/cargo/"),
        "CI workflow must configure cargo registry"
    );
    assert!(
        ci_yaml.contains("Bearer"),
        "CI workflow must configure cargo token with Bearer prefix"
    );
    assert!(
        !ci_yaml.contains("jq "),
        "CI workflow must not use jq command which is missing in CI container"
    );
    assert!(
        !ci_yaml.contains("[registries.lumen]"),
        "CI workflow must not configure duplicate lumen registry"
    );
}
