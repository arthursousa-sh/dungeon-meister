# DM-2: `meister-dice` (RNG com seed e expressões de dados)

Sprint: S0 Fundação. Depende de: DM-1. Bloqueia: DM-3.

## Contexto

Todo o motor precisa ser reproduzível: a mesma seed e as mesmas decisões produzem o mesmo jogo. Este crate é a base do determinismo. Ele não conhece regras de D&D, só dados, rolagens e probabilidades.

## Escopo

1. **Seed e fluxos.** `Seed(u64)`; `DiceRng` sobre ChaCha8 (`rand_chacha`) com `Stream::{Rules, Tactics, Oracle, World}`, cada fluxo independente (`set_stream`), de modo que mexer na IA não altera os dados das regras.
2. **Estado serializável.** `RngState` (seed e `word_pos` de cada fluxo) com serde, e restauração que continua a sequência exatamente de onde parou. `word_pos` é `u128`: o teste de ida e volta passa por **JSON** (o save é JSONL); TOML não guarda `u128`.
3. **`roll_die(sides)` sem viés**, com rejeição sobre `next_u32` implementada no projeto (não usar `gen_range`, que pode mudar entre versões do `rand`).
4. **Expressões.** `DiceExpr` como soma de termos `NdM` e constantes, com parse via `FromStr` de "1d6+2", "2d6 + 4", "3d4 + 3", "1d20-1". Erros com `thiserror`. Limites razoáveis (quantidade e faces) para evitar abuso.
5. **Registro de rolagens.** `Roll { expr, dice, modifier, total }` guardando cada dado individual. `RollMode::{Normal, Advantage, Disadvantage}` para o d20, registrando os dois dados e qual foi usado.
6. **Média de uma expressão** (aritmética inteira). A probabilidade de `d20 + bônus >= alvo` por modo (1 e 20 naturais) sai deste ticket: ninguém a usa antes da IA tática (DM-14) e da TUI (DM-28), e entra lá.
7. **CLI:** `meister roll <expr> [--seed N] [--adv|--dis]`, imprimindo a expressão, os dados e o total. Sem `--seed`, escolhe uma seed e a imprime, para a rolagem poder ser reproduzida.

## Fora de escopo

- Rolagens com significado de regra (ataque, dano, CD): DM-3 em diante.
- Fluxo `Oracle` além de existir como variante.

## Critérios de aceite

- `meister roll 2d6+3 --seed 7` imprime o mesmo resultado a cada execução.
- Testes unitários do parser (casos válidos e inválidos, espaços, sinais).
- Proptest: resultado dentro de [mínimo, máximo]; mesma seed dá a mesma sequência; `RngState` restaurado continua idêntico; fluxos são independentes entre si.
- Snapshot insta (formato json) de uma sequência fixa de rolagens, para detectar mudanças de comportamento do `rand`.
- Teste de uniformidade em `#[ignore]`.
- CI verde, inclusive `cargo deny check`: se uma dependência (proptest, insta) trouxer licença nova, só amplie o `allow` do `deny.toml` com licença permissiva e diga qual no commit.

## Verificação

```
cargo test -p meister-dice
cargo test -p meister-dice -- --ignored
cargo run -p meister -- roll 2d6+3 --seed 7   # repetir: saída idêntica
cargo clippy --workspace --all-targets -- -D warnings
```

## Pontos de estudo

Traits (`RngCore`, `SeedableRng`, `FromStr`), newtypes, `Result` e `thiserror`, serialização com serde, e por que a aritmética de rejeição elimina o viés do módulo (seed no RNG, item do documento).
