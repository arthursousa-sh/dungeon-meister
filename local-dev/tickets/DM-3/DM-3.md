# DM-3: Fundamentos de regras em `meister-rules`

Sprint: S0 Fundação. Depende de: DM-2. Fecha a Sprint 0.

## Contexto

Primeiros tipos de regras do motor: atributos, perícias, proficiência e CDs. Este é o oposto direto do problema do Python, em que o jogador digitava a rolagem e o LLM decidia o sucesso: aqui a CD, o modificador e o resultado são calculados em código, e o jogador só vê o rótulo de dificuldade.

## Escopo

1. **Atributos.** `Ability` (STR, DEX, CON, INT, WIS, CHA) e `AbilityScores`. `modifier(score)` com piso correto para valores abaixo de 10 (piso, não truncamento). Bônus de proficiência por nível (1 a 20).
2. **Perícias.** `Skill` (18, cada uma com seu atributo) e `Proficiency::{None, Proficient, Expertise}`.
3. **Dificuldade.** `Difficulty::{VeryEasy, Easy, Medium, Hard, VeryHard, NearlyImpossible}` mapeando para 5, 10, 15, 20, 25 e 30, com rótulo textual; `Dc`. A interface mostra o rótulo, nunca o número.
4. **Checagens.** Teste de perícia e teste de resistência contra uma CD, retornando o registro completo da rolagem (dados, modificadores, total, CD, resultado), com vantagem e desvantagem usando `meister-dice`.
5. *(removido na revisão de 21/12: valores passivos só são usados na exploração, DM-22, e entram lá.)*
6. **CLI:** `meister check --skill athletics --score 16 --proficient --level 2 --dc medium --seed 7`.

## Fora de escopo

- Fichas completas de criatura, combate, classes (DM-4 e DM-5).
- Dados do SRD (DM-4).

## Critérios de aceite

- Tabela de modificadores correta de 1 a 30 (por exemplo 8 e 9 dão -1, 10 e 11 dão 0, 1 dá -5).
- Proptest: modificador monotônico em relação à pontuação.
- Snapshot insta de checagens com seed fixa.
- `meister check ... --seed 7` produz a mesma saída em execuções repetidas e mostra o rótulo da dificuldade, não o número.
- CI verde.

## Verificação

```
cargo test --workspace
cargo run -p meister -- check --skill athletics --score 16 --proficient --level 2 --dc medium --seed 7
cargo clippy --workspace --all-targets -- -D warnings
```

## Pontos de estudo

Enums e pattern matching (`match` exaustivo em `Skill` e `Difficulty`), `Display`, `const fn`, e como tipos distintos para `Dc` e bônus impedem misturar valores no compilador.
