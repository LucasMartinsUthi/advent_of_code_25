# Advent of Code 2025

Projeto em Rust para resolver os desafios do Advent of Code 2025.

## Contexto para o Assistente (Claude)

Este arquivo serve como contexto para futuras conversas. Ao ler este README, o assistente deve entender:

### Regras do Projeto

1. **Ano atual**: 2025
2. **Advent of Code 2025**: Os desafios são liberados um por dia, de 1 a 25 de dezembro
3. **Data atual**: Verificar a data do sistema para saber quantos dias estão disponíveis
4. **Estrutura**: Cada dia tem seu próprio arquivo em `examples/dayXX.rs`

### Instruções para o Assistente

- **Sempre ler os READMEs** das subpastas antes de fazer alterações
- **Manter contexto**: Documentar decisões importantes nos READMEs
- **Criar apenas dias disponíveis**: Não criar arquivos para dias futuros do Advent of Code
- **Atualizar documentação**: Ao fazer alterações significativas, atualizar o README relevante

### Como Executar

```bash
# Executar um dia específico
cargo run --example day01
cargo run --example day02
# etc.
```

### Estrutura do Projeto

```
advent_of_code_25/
├── README.md           # Este arquivo (contexto geral)
├── Cargo.toml
├── src/
│   └── main.rs
├── examples/           # Soluções para cada dia
│   ├── README.md       # Contexto da pasta examples
│   └── dayXX.rs
└── input/              # Inputs dos puzzles
    └── README.md       # Contexto da pasta input
```

## Histórico de Conversas

### 2025-12-03 - Setup Inicial
- Criado projeto Rust para Advent of Code 2025
- Estrutura com pasta `examples/` para cada dia
- Pasta `input/` para os inputs dos puzzles
- Corrigido: Criar apenas os dias disponíveis (até a data atual)
