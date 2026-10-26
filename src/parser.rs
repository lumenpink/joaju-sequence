#[derive(Debug, Clone, PartialEq)]
pub struct Participant {
    pub id: String,
    pub label: String,
    pub is_actor: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowType {
    Sync,        // ->
    Async,       // -->
    Reply,       // <--
    DottedReply, // <-
}

#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub from: String,
    pub to: String,
    pub arrow: ArrowType,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SequenceDiagram {
    pub title: Option<String>,
    pub participants: Vec<Participant>,
    pub messages: Vec<Message>,
}

/// Helper to extract an optional quoted label: `id as "Label"`
fn parse_id_and_label(raw: &str) -> (String, String) {
    let raw = raw.trim();
    if let Some((id, rest)) = raw.split_once(" as ") {
        let label = rest.trim().trim_matches('"').trim_matches('\'').trim();
        (id.trim().to_string(), label.to_string())
    } else {
        (raw.to_string(), raw.to_string())
    }
}

pub fn parse_sequence_diagram(source: &str) -> Result<SequenceDiagram, String> {
    let mut title: Option<String> = None;
    let mut participants: Vec<Participant> = Vec::new();
    let mut messages: Vec<Message> = Vec::new();

    let mut participant_map: std::collections::HashSet<String> = std::collections::HashSet::new();

    for line in source.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("%%") || t.starts_with("//") {
            continue;
        }

        if t.eq_ignore_ascii_case("sequencediagram") {
            continue;
        }

        if let Some(t_title) = t.strip_prefix("title ") {
            title = Some(t_title.trim().to_string());
            continue;
        }

        if let Some(rest) = t.strip_prefix("actor ") {
            let (id, label) = parse_id_and_label(rest);
            if !participant_map.contains(&id) {
                participant_map.insert(id.clone());
                participants.push(Participant {
                    id,
                    label,
                    is_actor: true,
                });
            }
            continue;
        }

        if let Some(rest) = t.strip_prefix("participant ") {
            let (id, label) = parse_id_and_label(rest);
            if !participant_map.contains(&id) {
                participant_map.insert(id.clone());
                participants.push(Participant {
                    id,
                    label,
                    is_actor: false,
                });
            }
            continue;
        }

        // Parse message patterns: A -> B: text, A --> B: text, B <-- A: text, B <- A: text
        // Check arrows in order of decreasing delimiter length: `-->`, `<--`, `->`, `<-`
        let arrow_patterns = [
            ("-->", ArrowType::Async),
            ("<--", ArrowType::Reply),
            ("->", ArrowType::Sync),
            ("<-", ArrowType::DottedReply),
        ];

        let mut matched_message = false;
        for (pattern, arrow_type) in arrow_patterns {
            if let Some((left, right)) = t.split_once(pattern) {
                let from = left.trim().to_string();
                let (to, text) = if let Some((target, msg)) = right.split_once(':') {
                    (target.trim().to_string(), msg.trim().to_string())
                } else {
                    (right.trim().to_string(), String::new())
                };

                if from.is_empty() || to.is_empty() {
                    continue;
                }

                // Auto-infer participants if not declared
                if !participant_map.contains(&from) {
                    participant_map.insert(from.clone());
                    participants.push(Participant {
                        id: from.clone(),
                        label: from.clone(),
                        is_actor: false,
                    });
                }
                if !participant_map.contains(&to) {
                    participant_map.insert(to.clone());
                    participants.push(Participant {
                        id: to.clone(),
                        label: to.clone(),
                        is_actor: false,
                    });
                }

                messages.push(Message {
                    from,
                    to,
                    arrow: arrow_type,
                    text,
                });
                matched_message = true;
                break;
            }
        }

        if matched_message {
            continue;
        }
    }

    Ok(SequenceDiagram {
        title,
        participants,
        messages,
    })
}
