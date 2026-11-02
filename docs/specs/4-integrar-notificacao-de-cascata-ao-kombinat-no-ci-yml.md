# Spec 4: Integrar Notificação de Cascata ao Kombinat no ci.yml

## 1. Contexto e Motivação
Para que o orquestrador `kombinat` propague atualizações de versão de `joaju-sequence` para os repositórios downstream (`joaju`), a esteira CI deve notificar o daemon `kombinat` (`POST http://127.0.0.1:4040/api/cascade/dispatch`) após publicar a crate no registry canônico.

Além disso, a crate deve exportar `pub const VERSION: &str` no `src/lib.rs`.

## 2. Requisitos Técnicos
- Adicionar step de notificação ao daemon Kombinat no `.forgejo/workflows/ci.yml`.
- Exportar `pub const VERSION: &str = env!("CARGO_PKG_VERSION");` no `src/lib.rs`.
- Validar via teste `tests/version_spec.rs`.

## 3. Plano de Testes (DD-TDD)
- Fase 4: Teste comprovadamente falho cobrindo `VERSION` e o step de notificação do Kombinat no workflow.
- Fase 5: Implementação funcional.
- Fase 8: Testes verdes, clippy limpo, `cccp check --strict`.

## 4. Status de Conclusão
- [x] Step de notificação do Kombinat configurado em `.forgejo/workflows/ci.yml`.
- [x] `pub const VERSION: &str` exportado em `src/lib.rs`.
- [x] Suíte de testes 100% verde (`cargo test`).
- [x] 100% de conformidade Gosplan (`cccp check --strict`).
