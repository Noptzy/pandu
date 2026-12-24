use pandu_domain::ports::{SheetCell, SheetRow};

const DATE_NAMES: [&str; 1] = ["tanggal"];
const PRODUCT_NAMES: [&str; 2] = ["produk", "menu"];
const QUANTITY_NAMES: [&str; 1] = ["jumlah"];
const REVENUE_NAMES: [&str; 1] = ["pendapatan"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Columns {
    pub date: usize,
    pub product: usize,
    pub quantity: usize,
    pub revenue: usize,
}

fn position(header: &SheetRow, names: &[&str]) -> Option<usize> {
    header.cells.iter().position(|cell| match cell {
        SheetCell::Text(text) => {
            let found = text.trim().to_lowercase();
            names.contains(&found.as_str())
        }
        _ => false,
    })
}

impl Columns {
    pub fn locate(header: &SheetRow) -> Result<Self, Vec<&'static str>> {
        let date = position(header, &DATE_NAMES);
        let product = position(header, &PRODUCT_NAMES);
        let quantity = position(header, &QUANTITY_NAMES);
        let revenue = position(header, &REVENUE_NAMES);
        if let (Some(date), Some(product), Some(quantity), Some(revenue)) =
            (date, product, quantity, revenue)
        {
            return Ok(Self {
                date,
                product,
                quantity,
                revenue,
            });
        }
        Err([
            (date, DATE_NAMES[0]),
            (product, PRODUCT_NAMES[0]),
            (quantity, QUANTITY_NAMES[0]),
            (revenue, REVENUE_NAMES[0]),
        ]
        .into_iter()
        .filter_map(|(found, name)| found.is_none().then_some(name))
        .collect())
    }
}
