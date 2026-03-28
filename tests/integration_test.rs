use megastore_search::catalog::Catalog;
use megastore_search::product::Product;
use megastore_search::search::{SearchFilter, search};
use megastore_search::benchmark::generate_large_catalog;

fn build_catalog() -> Catalog {
    let mut catalog = Catalog::new();
    catalog.add_product(Product::new(1, "Notebook Dell",       "Dell",    "eletronicos", 3500.0));
    catalog.add_product(Product::new(2, "Smartphone Samsung",  "Samsung", "eletronicos", 1999.0));
    catalog.add_product(Product::new(3, "Tenis Nike",          "Nike",    "vestuario",    499.0));
    catalog.add_product(Product::new(4, "Monitor LG",          "LG",      "eletronicos", 1200.0));
    catalog.add_product(Product::new(5, "Camiseta Adidas",     "Adidas",  "vestuario",    120.0));
    catalog
}

#[test]
fn test_busca_por_nome_simples() {
    let catalog = build_catalog();
    let results = catalog.search_by_name("notebook");
    assert_eq!(results.len(), 1);
    assert!(results[0].name.contains("notebook"));
}

#[test]
fn test_busca_por_nome_multiplas_palavras() {
    let catalog = build_catalog();
    let results = catalog.search_by_name("tenis nike");
    assert!(!results.is_empty());
}

#[test]
fn test_busca_por_categoria() {
    let catalog = build_catalog();
    let results = catalog.search_by_category("eletronicos");
    assert_eq!(results.len(), 3);
}

#[test]
fn test_busca_por_marca() {
    let catalog = build_catalog();
    let results = catalog.search_by_brand("Nike");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].brand, "nike");
}

#[test]
fn test_busca_faixa_preco() {
    let catalog = build_catalog();
    let results = catalog.search_by_price_range(100.0, 1500.0);
    assert!(results.len() >= 3);
    for p in &results {
        assert!(p.price >= 100.0 && p.price <= 1500.0);
    }
}

#[test]
fn test_busca_combinada() {
    let catalog = build_catalog();
    let mut filter = SearchFilter::new();
    filter.brand = Some("Samsung".to_string());
    filter.category = Some("eletronicos".to_string());
    let results = search(&catalog, &filter);
    assert_eq!(results.len(), 1);
}

#[test]
fn test_busca_inexistente_retorna_vazio() {
    let catalog = build_catalog();
    let results = catalog.search_by_name("produto que nao existe");
    assert!(results.is_empty());
}

#[test]
fn test_busca_categoria_inexistente() {
    let catalog = build_catalog();
    let results = catalog.search_by_category("categoria falsa");
    assert!(results.is_empty());
}

#[test]
fn test_total_produtos() {
    let catalog = build_catalog();
    assert_eq!(catalog.total_products(), 5);
}

#[test]
fn test_escalabilidade_10k() {
    let catalog = generate_large_catalog(10_000);
    assert_eq!(catalog.total_products(), 10_000);

    let result = catalog.search_by_name_timed("produto");
    // busca deve completar em menos de 50 milissegundos
    assert!(result.duration.as_millis() < 50);
    assert!(result.total_found > 0);
}

#[test]
fn test_escalabilidade_50k() {
    let catalog = generate_large_catalog(50_000);
    assert_eq!(catalog.total_products(), 50_000);

    let result = catalog.search_by_category_timed("eletronicos");
    // busca deve completar em menos de 100 milissegundos
    assert!(result.duration.as_millis() < 100);
    assert!(result.total_found > 0);
}