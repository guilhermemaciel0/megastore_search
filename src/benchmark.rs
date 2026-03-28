use crate::catalog::Catalog;
use crate::product::Product;

/// Gera um catálogo com N produtos sintéticos para teste de escalabilidade
pub fn generate_large_catalog(size: u32) -> Catalog {
    let mut catalog = Catalog::new();

    let categories = ["eletronicos", "vestuario", "decoracao", "alimentos", "esportes"];
    let brands = ["Samsung", "Dell", "Nike", "Adidas", "Sony", "LG", "Philips", "Asus"];

    for i in 0..size {
        let category = categories[(i as usize) % categories.len()];
        let brand = brands[(i as usize) % brands.len()];
        let price = 50.0 + (i as f64 % 5000.0);

        let product = Product::new(
            i,
            &format!("Produto Modelo {}", i),
            brand,
            category,
            price,
        );
        catalog.add_product(product);
    }

    catalog
}

/// Exibe um relatório completo de benchmark
pub fn run_benchmark(catalog: &Catalog, label: &str) {
    println!("\n{}", "=".repeat(55));
    println!("  BENCHMARK — {}", label);
    println!("  Total de produtos no catálogo: {}", catalog.total_products());
    println!("{}", "=".repeat(55));

    // busca por nome — 100 iterações
    let avg_name = catalog.benchmark_search("produto", 100);
    println!("  Busca por nome   (100x): {:?} em média", avg_name);

    // busca por categoria — medição única com tempo
    let result_cat = catalog.search_by_category_timed("eletronicos");
    println!(
        "  Busca categoria  (1x):   {:?} | {} resultados",
        result_cat.duration, result_cat.total_found
    );

    // busca por nome com tempo detalhado
    let result_name = catalog.search_by_name_timed("produto");
    println!(
        "  Busca por nome   (1x):   {:?} | {} resultados",
        result_name.duration, result_name.total_found
    );

    println!("{}", "=".repeat(55));
}