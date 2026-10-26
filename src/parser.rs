#[derive(Debug, Clone, PartialEq)]
pub struct Participant {
    pub id: String,
    pub label: String,
    pub is_actor: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ArrowType {
    Sync,        // ->
    Async,       // -->
    Reply,       // <--
    DottedReply, // <-- / <--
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

pub fn parse_sequence_diagram(_source: &str) -> Result<SequenceDiagram, String> {
    Ok(SequenceDiagram {
        title: None,
        participants: Vec::new(),
        messages: Vec::new(),
    })
}
