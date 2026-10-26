use crate::parser::{ArrowType, SequenceDiagram};
use std::collections::HashMap;
use std::fmt::Write;

pub fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

pub fn render_sequence_svg(source: &str) -> Result<String, String> {
    let diagram = crate::parser::parse_sequence_diagram(source)?;
    render_diagram_svg(&diagram)
}

pub fn render_sequence_typst(source: &str) -> Result<String, String> {
    let svg = render_sequence_svg(source)?;
    let mut escaped_svg = String::with_capacity(svg.len() + 32);
    for c in svg.chars() {
        match c {
            '\\' => escaped_svg.push_str("\\\\"),
            '"' => escaped_svg.push_str("\\\""),
            _ => escaped_svg.push(c),
        }
    }

    Ok(format!(
        "#align(center)[#box(width: 95%)[#image.decode(\"{}\", width: 100%, fit: \"contain\")]]\n",
        escaped_svg
    ))
}

fn render_diagram_svg(diagram: &SequenceDiagram) -> Result<String, String> {
    let n = diagram.participants.len().max(1);
    let box_w = 110.0;
    let box_h = 34.0;
    let margin_x = 40.0;
    let gap_x = 50.0;
    let step_y = 48.0;

    let has_title = diagram.title.is_some();
    let top_y = if has_title { 60.0 } else { 30.0 };

    let total_w = margin_x * 2.0 + (n as f64) * box_w + ((n - 1) as f64) * gap_x;
    let messages_count = diagram.messages.len().max(1);
    let timeline_start_y = top_y + box_h;
    let timeline_end_y = timeline_start_y + (messages_count as f64) * step_y + 20.0;
    let total_h = timeline_end_y + box_h + 30.0;

    let mut x_map: HashMap<String, f64> = HashMap::new();
    for (i, p) in diagram.participants.iter().enumerate() {
        let center_x = margin_x + (i as f64) * (box_w + gap_x) + box_w / 2.0;
        x_map.insert(p.id.clone(), center_x);
    }

    let mut svg = String::new();
    writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}" width="100%" style="font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif; background-color: #ffffff;">"##,
        total_w, total_h
    ).unwrap();

    // Defs: markers
    writeln!(
        svg,
        r##"  <defs>
    <marker id="arrow-solid" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
      <path d="M 0 1 L 10 5 L 0 9 z" fill="#334155" />
    </marker>
    <marker id="arrow-open" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
      <path d="M 1 2 L 9 5 L 1 8" fill="none" stroke="#334155" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
    </marker>
  </defs>"##
    ).unwrap();

    // Title
    if let Some(ref title) = diagram.title {
        writeln!(
            svg,
            r##"  <text x="{}" y="28" font-size="15" font-weight="bold" fill="#1e293b" text-anchor="middle">{}</text>"##,
            total_w / 2.0,
            escape_xml(title)
        ).unwrap();
    }

    // Lifelines (vertical dashed lines)
    for p in &diagram.participants {
        if let Some(&center_x) = x_map.get(&p.id) {
            writeln!(
                svg,
                r##"  <line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#cbd5e1" stroke-width="1.5" stroke-dasharray="5 4" />"##,
                center_x, timeline_start_y, center_x, timeline_end_y
            ).unwrap();
        }
    }

    // Participant boxes (top and bottom)
    for p in &diagram.participants {
        if let Some(&center_x) = x_map.get(&p.id) {
            let left_x = center_x - box_w / 2.0;

            // Top Box
            writeln!(
                svg,
                r##"  <rect x="{}" y="{}" width="{}" height="{}" rx="4" fill="#f8fafc" stroke="#64748b" stroke-width="1.2" />"##,
                left_x, top_y, box_w, box_h
            ).unwrap();
            writeln!(
                svg,
                r##"  <text x="{}" y="{}" font-size="12" font-weight="600" fill="#0f172a" text-anchor="middle" dominant-baseline="middle">{}</text>"##,
                center_x,
                top_y + box_h / 2.0,
                escape_xml(&p.label)
            ).unwrap();

            // Bottom Box
            writeln!(
                svg,
                r##"  <rect x="{}" y="{}" width="{}" height="{}" rx="4" fill="#f8fafc" stroke="#64748b" stroke-width="1.2" />"##,
                left_x, timeline_end_y, box_w, box_h
            ).unwrap();
            writeln!(
                svg,
                r##"  <text x="{}" y="{}" font-size="12" font-weight="600" fill="#0f172a" text-anchor="middle" dominant-baseline="middle">{}</text>"##,
                center_x,
                timeline_end_y + box_h / 2.0,
                escape_xml(&p.label)
            ).unwrap();
        }
    }

    // Messages
    for (idx, msg) in diagram.messages.iter().enumerate() {
        let x_from = x_map.get(&msg.from).copied().unwrap_or(margin_x);
        let x_to = x_map.get(&msg.to).copied().unwrap_or(margin_x + box_w);
        let y = timeline_start_y + 24.0 + (idx as f64) * step_y;

        let (marker, dash) = match msg.arrow {
            ArrowType::Sync => (r#"marker-end="url(#arrow-solid)""#, ""),
            ArrowType::Async => (
                r#"marker-end="url(#arrow-open)""#,
                r#"stroke-dasharray="4 3""#,
            ),
            ArrowType::Reply => (
                r#"marker-end="url(#arrow-open)""#,
                r#"stroke-dasharray="4 3""#,
            ),
            ArrowType::DottedReply => (r#"marker-end="url(#arrow-solid)""#, ""),
        };

        // Arrow line
        writeln!(
            svg,
            r##"  <line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#334155" stroke-width="1.5" {} {} />"##,
            x_from, y, x_to, y, dash, marker
        ).unwrap();

        // Message text
        if !msg.text.is_empty() {
            let mid_x = (x_from + x_to) / 2.0;
            writeln!(
                svg,
                r##"  <text x="{}" y="{}" font-size="11" fill="#334155" text-anchor="middle">{}</text>"##,
                mid_x,
                y - 6.0,
                escape_xml(&msg.text)
            ).unwrap();
        }
    }

    writeln!(svg, "</svg>").unwrap();
    Ok(svg)
}
