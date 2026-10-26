# Technical Specification: Deterministic Sequence Diagrams Engine (joaju-sequence)

- **Ticket:** #1 (linked to joaju#60)
- **Branch:** `1-feat-sequence-motor-deterministico-de-diagramas-de-sequencia`
- **Standard:** GOST DD-TDD v1.1.0
- **Status:** Phase 3: Spec (Review & Discussion)

---

## 1. Overview & Scope

This specification defines **`joaju-sequence`**, a pure Rust satellite crate for parsing and rendering deterministic temporal sequence diagrams.

It replaces the legacy dependence on Kroki (Mermaid / PlantUML) by generating:
1. Native Typst layout code (with publication-grade typography sharing document styles);
2. Standalone, scalable SVG output for CLI, preview, and Web consumption.

---

## 2. Architecture & Pipeline

```mermaid
flowchart TD
    SRC["Source Text (Mermaid / PlantUML syntax)"] --> LEX["Lexer: tokens & directives"]
    LEX --> PARSE["Parser: AST (Participants, Messages, Lifelines, Activations, Notes)"]
    PARSE --> LAYOUT["Layout Engine: Compute X columns & Y timeline coordinates"]
    LAYOUT --> REND_TYP["Typst Generator (#rect, #line, #place, #align)"]
    LAYOUT --> REND_SVG["SVG Generator (<svg>, <line>, <path>, <rect>, <text>)"]
    REND_TYP --> TYP_OUT["Typst Markup Output"]
    REND_SVG --> SVG_OUT["Standalone SVG Output"]
```

---

## 3. Declarative Sequence Syntax

### 3.1 Diagram Header & Title
- Optional `sequenceDiagram` prefix (Mermaid compatibility).
- `title Título do Diagrama`

### 3.2 Participants & Actors
- `participant Nome`
- `participant Id as "Nome Exibido"`
- `actor Usuaria as "Usuária Final"`
- Automatic participant inference if referenced directly in messages.

### 3.3 Message Arrows
- `A -> B: Mensagem síncrona` (seta sólida preenchida `->`)
- `A --> B: Mensagem assíncrona` (seta tracejada com ponta aberta `-->`)
- `B <-- A: Resposta síncrona` (seta tracejada reversa `<--`)
- `B <- A: Resposta sólida` (seta sólida reversa `<-`)
- Auto-activation syntax:
  - `A ->+ B: Mensagem`: ativa o participante `B`.
  - `B -->- A: Resposta`: desativa o participante `B`.

### 3.4 Explicit Activations & Deactivations
- `activate B`
- `deactivate B`

### 3.5 Notes & Dividers
- `Note over A: Valida credenciais`
- `Note over A, B: Canal seguro mTLS`
- `== Título de Seção ==` (divisor horizontal de fase)

---

## 4. Geometric Layout Model

1. **Columns ($X$ coordinates):**
   - For $N$ participants, calculate spacing: $X_i = \text{margin} + i \cdot \text{col\_width} + \frac{\text{col\_width}}{2}$.
   - Participant boxes drawn at $(X_i, Y_{\text{top}})$ and optionally repeated at $(X_i, Y_{\text{bottom}})$.
2. **Timeline ($Y$ coordinates):**
   - Lifeline vertical dashed lines from header box to footer.
   - Each event (message, divider, note) advances $Y$ by $\Delta Y$ (default: `36pt` / `48px`).
3. **Arrows:**
   - From $X_{\text{from}}$ to $X_{\text{to}}$ at level $Y_k$.
   - Label placed horizontally centered at $(X_{\text{from}} + X_{\text{to}}) / 2$ with vertical offset $-10\text{pt}$.
4. **Activation Bars:**
   - Vertical rectangles centered on lifeline with width $8\text{pt}$, spanning from activation $Y_{\text{start}}$ to deactivation $Y_{\text{end}}$.

---

## 5. Test Suite & Acceptance Criteria (GOST DD-TDD)

1. **Parser Tests (`tests/test_parser.rs`):**
   - Parse participant declarations (with alias and actor distinction).
   - Parse all arrow types (`->`, `-->`, `<-`, `<--`, `->+`, `-->-`).
   - Parse section dividers and notes.
2. **Layout & SVG Tests (`tests/test_svg.rs`):**
   - Render complete SVG with `<svg>`, `<line>`, `<rect>`, and `<text>`.
   - Verify non-empty SVG, coordinate ordering $X_A < X_B$ for $A \to B$.
3. **Typst Generator Tests (`tests/test_typst.rs`):**
   - Render Typst markup containing layout blocks.
   - Verify zero panics on empty or single-participant diagrams.
