use std::sync::Arc;

use serde_json::{Value, json};

use super::schema::declaration;
use crate::assistant::kitchen_phrases::sales_answer;
use crate::assistant::kitchen_queries::KitchenQueries;
use crate::assistant::model::ToolDeclaration;
use crate::assistant::tool::{Tool, ToolAccess, ToolContext, ToolFuture, ToolOutput};
use crate::assistant::tool_error::ToolError;
use crate::sales::SalesDigest;

const DESCRIPTION: &str = "Membaca ringkasan penjualan usaha pemilik 30 hari terakhir: jumlah terjual, pendapatan, menu paling laku, dan jumlah baris penjualan ganda.";

fn rows_read(digest: &SalesDigest) -> String {
    match digest.duplicates {
        0 => format!("{} baris", digest.rows),
        found => format!("{} baris, {found} di antaranya ganda", digest.rows),
    }
}

pub struct ReadSales {
    kitchen: Arc<dyn KitchenQueries>,
}

impl ReadSales {
    #[must_use]
    pub fn new(kitchen: Arc<dyn KitchenQueries>) -> Self {
        Self { kitchen }
    }

    async fn read(&self, context: &ToolContext) -> Result<ToolOutput, ToolError> {
        let owner = context.owner.ok_or(ToolError::NotAllowed)?;
        let digest = self.kitchen.sales(&owner).await?;
        let best: Vec<Value> = digest
            .best
            .iter()
            .map(|sold| {
                json!({
                    "menu": sold.name,
                    "terjual": sold.units,
                    "pendapatan_rupiah": sold.revenue,
                })
            })
            .collect();
        Ok(ToolOutput {
            data: json!({
                "dari": digest.from,
                "sampai": digest.to,
                "baris_penjualan": digest.rows,
                "total_terjual": digest.units,
                "total_pendapatan_rupiah": digest.revenue,
                "menu_terjual": digest.sold_menus,
                "paling_laku": best,
                "baris_ganda": digest.duplicates,
            }),
            detail: rows_read(&digest),
            answer: sales_answer(&digest),
            ..ToolOutput::default()
        })
    }
}

impl Tool for ReadSales {
    fn declaration(&self) -> ToolDeclaration {
        declaration("read_sales", DESCRIPTION, &json!({}), &[])
    }

    fn access(&self) -> ToolAccess {
        ToolAccess::Owner
    }

    fn title(&self, _args: &Value) -> String {
        "Membaca penjualan 30 hari".to_owned()
    }

    fn run<'a>(&'a self, context: &'a ToolContext, _args: &'a Value) -> ToolFuture<'a> {
        Box::pin(self.read(context))
    }
}
