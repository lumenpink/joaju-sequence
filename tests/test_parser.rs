use joaju_sequence::parser::{parse_sequence_diagram, ArrowType};

#[test]
fn test_parse_participants_and_actors() {
    let source = r#"
    participant Client as "Frontend Web"
    actor User as "Dona Maria"
    participant API as "Backend API"
    "#;

    let diag = parse_sequence_diagram(source).expect("Should parse participants");
    assert_eq!(diag.participants.len(), 3);

    assert_eq!(diag.participants[0].id, "Client");
    assert_eq!(diag.participants[0].label, "Frontend Web");
    assert!(!diag.participants[0].is_actor);

    assert_eq!(diag.participants[1].id, "User");
    assert_eq!(diag.participants[1].label, "Dona Maria");
    assert!(diag.participants[1].is_actor);

    assert_eq!(diag.participants[2].id, "API");
    assert_eq!(diag.participants[2].label, "Backend API");
}

#[test]
fn test_parse_messages_and_arrows() {
    let source = r#"
    Alice -> Bob: Solicitação Síncrona
    Bob --> Charlie: Notificação Assíncrona
    Charlie <-- Bob: Resposta Síncrona
    Bob <- Alice: Confirmação Final
    "#;

    let diag = parse_sequence_diagram(source).expect("Should parse messages");
    assert_eq!(diag.messages.len(), 4);

    assert_eq!(diag.messages[0].from, "Alice");
    assert_eq!(diag.messages[0].to, "Bob");
    assert_eq!(diag.messages[0].arrow, ArrowType::Sync);
    assert_eq!(diag.messages[0].text, "Solicitação Síncrona");

    assert_eq!(diag.messages[1].from, "Bob");
    assert_eq!(diag.messages[1].to, "Charlie");
    assert_eq!(diag.messages[1].arrow, ArrowType::Async);

    assert_eq!(diag.messages[2].from, "Charlie");
    assert_eq!(diag.messages[2].to, "Bob");
    assert_eq!(diag.messages[2].arrow, ArrowType::Reply);

    assert_eq!(diag.messages[3].from, "Bob");
    assert_eq!(diag.messages[3].to, "Alice");
    assert_eq!(diag.messages[3].arrow, ArrowType::DottedReply);

    // Auto-inferred participants: Alice, Bob, Charlie
    assert_eq!(diag.participants.len(), 3);
}

#[test]
fn test_parse_mermaid_prefixed_diagram() {
    let source = r#"
    sequenceDiagram
    title Fluxo de Checkout
    Cliente -> Loja: Criar Pedido
    "#;

    let diag = parse_sequence_diagram(source).expect("Should ignore sequenceDiagram prefix");
    assert_eq!(diag.title, Some("Fluxo de Checkout".to_string()));
    assert_eq!(diag.messages.len(), 1);
}
