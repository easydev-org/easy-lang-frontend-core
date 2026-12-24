# easy-lang-frontend-core

Shared frontend spine for the easy-lang demo frontends:

* `frontend-core/` (crate `easy-lang-frontend-core`, lib `easy_frontend_core`) — the shared brace/sexpr/python/erlang/... parsers, AST, IR emitter
  (`emit_program`), semantic type layer (`semantic`), ownership/typecheck passes.
* `sdk/easy-lang-sdk/` — the wasm plugin SDK (`Plugin` trait, `easy_lang_plugin!` macro,
  ABI v4 exports).

Every demo language frontend (`easy-lang-frontend-jamo`, `-chamo`, `-jsomo`, `-eramo`,
`-cimo`, `-komo`, `-damo`) depends on this repo and lowers onto `easy-lang-ir`.
