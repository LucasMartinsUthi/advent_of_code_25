# Examples - Soluções dos Desafios

Esta pasta contém as soluções para cada dia do Advent of Code 2025.

## Contexto para o Assistente

### Regras

1. **Criar arquivo apenas quando o dia estiver disponível** no Advent of Code
2. **Nomenclatura**: `dayXX.rs` (ex: `day01.rs`, `day02.rs`)
3. **Cada arquivo** deve ser um binário independente com `fn main()`

### Como Executar

```bash
cargo run --example day01
cargo run --example day02
cargo run --example day03
```

### Status dos Dias

| Dia | Status | Descrição |
|-----|--------|-----------|
| 01  | ⬜ Pendente | - |
| 02  | ⬜ Pendente | - |
| 03  | ⬜ Pendente | - |

### Padrão de Código

```rust
fn main() {
    println!("Advent of Code 2025 - Day XX");

    // Ler input
    let input = include_str!("../input/dayXX.txt");

    // Part 1
    let part1 = solve_part1(input);
    println!("Part 1: {}", part1);

    // Part 2
    let part2 = solve_part2(input);
    println!("Part 2: {}", part2);
}
```

## Histórico

### 2025-12-03
- Estrutura inicial criada com dias 1-3 disponíveis
