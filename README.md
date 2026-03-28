# Sistema de Busca Otimizado para Catálogo de Produtos — MegaStore

## Descrição do Projeto

Este projeto implementa um sistema de busca otimizado para o catálogo de produtos da **MegaStore**, uma gigante do varejo com milhões de produtos em sua plataforma de e-commerce. O sistema foi desenvolvido em **Rust** utilizando estruturas de dados baseadas em tabelas hash (HashMap) para garantir buscas rápidas, precisas e escaláveis.

O sistema resolve o problema central da MegaStore: buscas lentas e imprecisas que levavam à frustração dos clientes e perda de vendas. Com índices invertidos construídos sobre HashMap, o sistema realiza buscas em tempo O(1) médio para consultas exatas e O(k) para buscas por palavras-chave, onde k é o número de palavras na consulta.

---

## Tecnologias Utilizadas

- **Rust** (edição 2021) — linguagem principal, escolhida por segurança de memória, alto desempenho e suporte nativo a concorrência
- **std::collections::HashMap** — estrutura de dados central para indexação e busca
- **std::time::Instant** e **Duration** — medição de desempenho em tempo de execução
- **cargo test** — ferramenta nativa de testes unitários e de integração do Rust
- **cargo build --release** — compilação otimizada para benchmarks reais

---

## Estrutura do Repositório

```
megastore_search/
├── src/
│   ├── main.rs          # Ponto de entrada e demonstração do sistema
│   ├── lib.rs           # Exportação dos módulos públicos
│   ├── product.rs       # Estrutura de dados do Produto
│   ├── catalog.rs       # Catálogo com índices HashMap e métricas de busca
│   ├── search.rs        # Busca combinada com filtros múltiplos
│   └── benchmark.rs     # Gerador de dados e relatório de escalabilidade
├── tests/
│   └── integration_test.rs  # Testes unitários e de integração (11 testes)
├── Cargo.toml           # Configuração e dependências do projeto
└── README.md            # Este arquivo
```

---

## Como Executar o Sistema de Busca

### Pré-requisitos

- Rust instalado (versão 1.70 ou superior)
- Verificar instalação: `rustc --version`

### Compilar e Executar

```bash
# Clonar o repositório
git clone https://github.com/SEU_USUARIO/megastore_search.git
cd megastore_search

# Executar em modo desenvolvimento
cargo run

# Executar em modo release (desempenho máximo — recomendado para benchmarks)
cargo build --release
./target/release/megastore_search
```

---

## Como Executar os Testes

```bash
# Executar todos os testes
cargo test

# Executar testes com saída detalhada
cargo test -- --nocapture

# Executar um teste específico
cargo test test_escalabilidade_50k
```

O projeto possui **11 testes** cobrindo:
- Busca por nome simples e múltiplas palavras
- Busca por categoria e marca
- Busca por faixa de preço
- Busca combinada com filtros
- Casos de borda (busca inexistente, categoria falsa)
- Escalabilidade com 10.000 e 50.000 produtos

---

## Exemplos de Uso

### Busca por nome
```rust
let results = catalog.search_by_name("notebook");
// Retorna todos os produtos com "notebook" no nome
```

### Busca por categoria
```rust
let results = catalog.search_by_category("eletronicos");
// Retorna todos os eletrônicos do catálogo
```

### Busca por marca
```rust
let results = catalog.search_by_brand("Samsung");
// Retorna todos os produtos da marca Samsung
```

### Busca por faixa de preço
```rust
let results = catalog.search_by_price_range(500.0, 2000.0);
// Retorna produtos entre R$500 e R$2000
```

### Busca combinada com filtros
```rust
let mut filter = SearchFilter::new();
filter.brand = Some("Samsung".to_string());
filter.category = Some("eletronicos".to_string());
filter.max_price = Some(3000.0);
let results = search(&catalog, &filter);
```

### Busca com medição de tempo
```rust
let result = catalog.search_by_name_timed("notebook");
println!("Encontrados {} produtos em {:?}", result.total_found, result.duration);
```

---

## Arquitetura do Sistema

O sistema é composto por quatro módulos principais:

**`product`** — Define a estrutura `Product` com campos id, name, brand, category e price. Os campos de texto são normalizados para minúsculas na criação, garantindo buscas case-insensitive.

**`catalog`** — Núcleo do sistema. Mantém quatro HashMaps simultâneos:
- `by_id`: HashMap<u32, Product> — acesso direto por ID em O(1)
- `by_name`: HashMap<String, Vec<u32>> — índice invertido por palavras do nome
- `by_category`: HashMap<String, Vec<u32>> — índice por categoria
- `by_brand`: HashMap<String, Vec<u32>> — índice por marca

**`search`** — Implementa a busca combinada com múltiplos filtros opcionais (nome, categoria, marca, faixa de preço), aplicados sequencialmente sobre os candidatos.

**`benchmark`** — Gera catálogos sintéticos de grande volume e produz relatórios de desempenho com tempo médio sobre múltiplas iterações.

---

## Algoritmos e Estruturas de Dados

### HashMap (Tabela Hash)

A estrutura central escolhida foi o `HashMap` da biblioteca padrão do Rust (`std::collections::HashMap`), que implementa internamente uma tabela hash com política de rehashing automático.

**Por que HashMap?**
- Busca por chave exata em **O(1) amortizado**
- Inserção em **O(1) amortizado**
- Sem necessidade de dados ordenados para buscas por texto

### Índice Invertido

Para buscas por nome, o sistema constrói um índice invertido: cada palavra do nome do produto é mapeada para uma lista de IDs dos produtos que contêm aquela palavra. Isso permite buscas por qualquer palavra do nome sem varrer todo o catálogo.

```
"notebook dell" → {
    "notebook" → [1, 2],
    "dell"     → [1, 8, 10]
}
```

### Complexidade de Tempo

| Operação              | Complexidade |
|-----------------------|-------------|
| Inserção de produto   | O(w) onde w = palavras no nome |
| Busca por ID          | O(1)        |
| Busca por nome        | O(k) onde k = palavras na query |
| Busca por categoria   | O(1)        |
| Busca por marca       | O(1)        |
| Busca por preço       | O(n)        |

---

## Considerações sobre Desempenho e Escalabilidade

Os benchmarks foram executados em modo `cargo run` (desenvolvimento). Resultados representativos:

| Volume do Catálogo | Busca por Nome | Busca por Categoria |
|--------------------|---------------|---------------------|
| 1.000 produtos     | < 1 µs        | < 1 µs              |
| 10.000 produtos    | < 5 µs        | < 5 µs              |
| 50.000 produtos    | < 20 µs       | < 10 µs             |

Em modo `--release` (compilação otimizada), os tempos são aproximadamente 3 a 5 vezes menores.

**Escalabilidade:** O sistema escala horizontalmente. Para volumes acima de 1 milhão de produtos, recomenda-se a adição de sharding por categoria ou o uso de estruturas concorrentes (`DashMap`) para acesso paralelo.

**Uso de memória:** Cada produto ocupa cerca de 200–400 bytes dependendo do tamanho dos campos de texto. Um catálogo com 1 milhão de produtos ocupa aproximadamente 200–400 MB de RAM.

---

## Licença

Este projeto é distribuído sob a licença MIT.

```
MIT License — Copyright (c) 2025
```
