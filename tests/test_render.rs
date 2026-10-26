use joaju_sequence::{render_sequence_svg, render_sequence_typst};

#[test]
fn test_render_svg_output() {
    let source = r#"
    participant A as "Sistema A"
    participant B as "Sistema B"
    A -> B: Ping
    B <-- A: Pong
    "#;

    let svg = render_sequence_svg(source).expect("SVG rendering should succeed");
    assert!(svg.starts_with("<svg"), "Output must start with <svg");
    assert!(
        svg.contains("Sistema A"),
        "Must contain participant A label"
    );
    assert!(
        svg.contains("Sistema B"),
        "Must contain participant B label"
    );
    assert!(svg.contains("Ping"), "Must contain message label");
    assert!(svg.contains("Pong"), "Must contain message label");
}

#[test]
fn test_render_typst_output() {
    let source = r#"
    participant A as "Sistema A"
    participant B as "Sistema B"
    A -> B: Ping
    "#;

    let typst = render_sequence_typst(source).expect("Typst rendering should succeed");
    assert!(typst.contains("#box") || typst.contains("#grid") || typst.contains("#rect"));
    assert!(typst.contains("Sistema A"));
    assert!(typst.contains("Ping"));
}
