# DM-1: Repositório 2.0 (workspace Rust, licenças, CI)

> **Concluído em 21/12/2026**, com duas mudanças em relação ao texto abaixo: o repositório 2.0 é novo (`arthursousa-sh/dungeon-meister`, só com o histórico da 2.0) e o Python ficou no repo antigo, arquivado, com a tag `v1.0.0`; o fluxo é commit direto na `main` com CI verde, sem branch nem PR por ticket. O texto abaixo é o ticket original.

Sprint: S0 Fundação. Depende de: nada. Bloqueia: DM-2, DM-3.
Documentos de referência: `docs/design/dungeon-meister-2.0.md`, `docs/roadmap.md` (ainda não versionados; entram neste PR).

## Contexto

A versão atual do repositório `verocai-vrc/DungeonMAIster` é a prova de conceito em Python. A 2.0 é uma reescrita em Rust em que o código resolve todas as regras. Este ticket prepara o terreno: preserva o Python numa tag, limpa a `main`, monta o workspace Cargo e a integração contínua. Nenhuma regra de jogo é implementada aqui.

## Escopo

1. **Tag do legado.** Criar a tag anotada `v1.0.0` em `3e2296c` ("Python proof of concept") e enviá-la ao remoto. **Pedir confirmação ao autor antes do push.**
2. **Limpeza.** Remover da `main`: `backend/`, `frontend/`, `DATA/` (ChromaDB, PDF do SRD e JSONs antigos), `quickstart.py`, `requirements.txt`, `to-do.md`, `Project Game Design Document.md`. O conteúdo continua acessível pela tag.
3. **`.gitignore` novo:** `/target`, `local-dev/`, `.agentic-sdlc/`, `saves/`, arquivos de editor (`.vscode/`, `.idea/`, `*.swp`).
4. **Licenças:** `LICENSE-MIT`, `LICENSE-APACHE` e `NOTICE.md` com os avisos exatos de atribuição:
   - SRD 5.2.1: "This work includes material from the System Reference Document 5.2.1 ("SRD 5.2.1") by Wizards of the Coast LLC, available at https://www.dndbeyond.com/srd. The SRD 5.2.1 is licensed under the Creative Commons Attribution 4.0 International License, available at https://creativecommons.org/licenses/by/4.0/legalcode."
   - SRD 5.1: usar o aviso oficial do SRD 5.1 (CC-BY 4.0). Conferir o texto no documento oficial da Wizards antes de gravá-lo; não inventar a redação.
   - Não incluir nenhuma outra atribuição à Wizards. O projeto pode se declarar "5E compatible".
5. **README.md** em inglês: visão ("a 5E compatible solo engine where code resolves every rule"), status (em desenvolvimento), como compilar e testar, link para a tag `v1.0.0`, licenças.
6. **Documentação:** versionar `docs/design/dungeon-meister-2.0.md` e `docs/roadmap.md` (já escritos no working tree).
7. **Workspace Cargo:**
   - `Cargo.toml` raiz: `[workspace] members = ["crates/*"]`, `resolver = "3"`, `[workspace.package]` com `edition = "2024"`, `version = "2.0.0-dev"`, `license = "MIT OR Apache-2.0"`, `rust-version`; `[workspace.dependencies]`; `[workspace.lints]` com `unsafe_code = "forbid"` e grupos úteis do clippy.
   - `rust-toolchain.toml` fixando o canal estável atual (1.98) com `rustfmt` e `clippy`.
   - `crates/dice` (`meister-dice`) e `crates/rules` (`meister-rules`): bibliotecas vazias, apenas com documentação de módulo explicando a responsabilidade do crate.
   - `crates/meister` (binário `meister`): `clap` com `--version`; sem subcomandos ainda.
   - Todos herdam configuração e lints do workspace.
8. **CI:** `.github/workflows/ci.yml` em push e PR na `main`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`. Mais `deny.toml` aceitando MIT, Apache-2.0, Unicode-3.0 e similares conforme as dependências exigirem.

## Fora de escopo

- Qualquer lógica de dados, regras ou RNG (DM-2, DM-3).
- Importação dos JSONs do SRD (DM-4).
- Reescrita do histórico git.

## Critérios de aceite

- CI verde no PR.
- `cargo run -p meister -- --version` imprime `meister 2.0.0-dev`.
- `git ls-files` não lista `.py`, `.pyc`, `DATA/` nem binários do ChromaDB.
- `git show v1.0.0` aponta para `3e2296c`.
- `NOTICE.md` contém os dois avisos do SRD.

## Verificação

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
cargo run -p meister -- --version
git ls-files | grep -E '\.(py|pyc)$|^DATA/' || echo "limpo"
```

## Regras do processo

- Commits em Conventional Commits, sem nenhuma linha de atribuição de IA (regra do `~/.claude/CLAUDE.md`).
- Branch `feat/DM-1/rust-workspace`. A tag e o push exigem confirmação explícita do autor.
- O working tree tem `docs/` não versionado: leve-o para a branch deste ticket.

## Pontos de estudo

Módulos, crates e workspaces Cargo; herança de configuração com `workspace = true`; `[workspace.lints]`; diferença entre crate de biblioteca e binário.
