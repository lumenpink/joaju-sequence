use crate::parser::parse_sequence_diagram;

pub fn render_sequence_typst(source: &str) -> Result<String, String> {
    let _diagram = parse_sequence_diagram(source)?;
    Ok("#box[]".to_string())
}

pub fn render_sequence_svg(source: &str) -> Result<String, String> {
    let _diagram = parse_sequence_diagram(source)?;
    Ok("<svg></svg>".to_string())
}
