mod product;
mod catalog;
mod search;
mod benchmark;

use product::Product;
use catalog::Catalog;
use search::{SearchFilter, search};
use benchmark::{generate_large_catalog, run_benchmark};

fn main() {
    // ── 1. CATÁLOGO DEMONSTRAÇÃO ──────────────────────────────
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║     MegaStore — Sistema de Busca Otimizado           ║");
    println!("╚══════════════════════════════════════════════════════╝");

    let mut catalog = Catalog::new();

    let products = vec![
        Product::new(1,  "Notebook Dell Inspiron",    "Dell",     "eletronicos", 3500.0),
        Product::new(2,  "Notebook Samsung Book",     "Samsung",  "eletronicos", 2800.0),
        Product::new(3,  "Smartphone Samsung Galaxy", "Samsung",  "eletronicos", 1999.0),
        Product::new(4,  "Smartphone Sony Xperia",    "Sony",     "eletronicos", 2400.0),
        Product::new(5,  "Camiseta Polo Masculina",   "Nike",     "vestuario",   150.0),
        Product::new(6,  "Tenis Nike Air Max",        "Nike",     "vestuario",   499.0),
        Product::new(7,  "Tenis Adidas Ultraboost",   "Adidas",   "vestuario",   599.0),
        Product::new(8,  "Sofa Retratil 3 Lugares",   "Tok&Stok", "decoracao",  1800.0),
        Product::new(9,  "Cadeira Gamer Pro",         "Razer",    "eletronicos", 1200.0),
        Product::new(10, "Monitor Dell 27 polegadas", "Dell",     "eletronicos", 1500.0),
        Product::new(11, "Monitor LG UltraWide",      "LG",       "eletronicos", 1800.0),
        Product::new(12, "Arroz Integral 5kg",        "Tio Joao", "alimentos",    25.0),
    ];

    for p in products {
        catalog.add_product(p);
    }

    println!("\nTotal de produtos carregados: {}", catalog.total_products());

    // ── 2. BUSCAS DEMONSTRAÇÃO ────────────────────────────────
    println!("\n── Busca por nome: 'notebook' ──");
    for p in catalog.search_by_name("notebook") {
        println!("  {} | R$ {:.2}", p.name, p.price);
    }

    println!("\n── Busca por nome: 'monitor' ──");
    for p in catalog.search_by_name("monitor") {
        println!("  {} | R$ {:.2}", p.name, p.price);
    }

    println!("\n── Busca por categoria: 'eletronicos' ──");
    for p in catalog.search_by_category("eletronicos") {
        println!("  {} | {} | R$ {:.2}", p.name, p.brand, p.price);
    }

    println!("\n── Busca por marca: 'Nike' ──");
    for p in catalog.search_by_brand("Nike") {
        println!("  {} | R$ {:.2}", p.name, p.price);
    }

    println!("\n── Busca por faixa de preço: R$400 a R$2000 ──");
    let mut por_preco = catalog.search_by_price_range(400.0, 2000.0);
    por_preco.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap());
    for p in por_preco {
        println!("  {} | R$ {:.2}", p.name, p.price);
    }

    println!("\n── Busca combinada: Samsung + Eletronicos ──");
    let mut filtro = SearchFilter::new();
    filtro.brand = Some("Samsung".to_string());
    filtro.category = Some("eletronicos".to_string());
    for r in search(&catalog, &filtro) {
        println!("  {}", r);
    }

    println!("\n── Busca com tempo medido: 'notebook' ──");
    let resultado = catalog.search_by_name_timed("notebook");
    println!(
        "  Encontrados: {} produto(s) em {:?}",
        resultado.total_found, resultado.duration
    );

    // ── 3. BENCHMARK DE ESCALABILIDADE ───────────────────────
    println!("\n\n╔══════════════════════════════════════════════════════╗");
    println!("║     TESTES DE ESCALABILIDADE                         ║");
    println!("╚══════════════════════════════════════════════════════╝");

    let catalogo_1k  = generate_large_catalog(1_000);
    let catalogo_10k = generate_large_catalog(10_000);
    let catalogo_50k = generate_large_catalog(50_000);

    run_benchmark(&catalogo_1k,  "1.000 produtos");
    run_benchmark(&catalogo_10k, "10.000 produtos");
    run_benchmark(&catalogo_50k, "50.000 produtos");

    println!("\nSistema finalizado com sucesso.\n");
}