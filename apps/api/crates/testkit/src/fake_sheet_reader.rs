use std::future::ready;
use std::sync::{Arc, Mutex};

use pandu_domain::ports::{SheetCell, SheetError, SheetReader, SheetRow};

#[derive(Clone)]
pub struct FakeSheetReader {
    answer: Arc<Mutex<Result<Vec<SheetRow>, SheetError>>>,
}

impl Default for FakeSheetReader {
    fn default() -> Self {
        Self {
            answer: Arc::new(Mutex::new(Ok(Vec::new()))),
        }
    }
}

impl FakeSheetReader {
    pub fn answer_with(&self, rows: Vec<SheetRow>) {
        *self.answer.lock().expect("answer lock") = Ok(rows);
    }

    pub fn fail_with(&self, error: SheetError) {
        *self.answer.lock().expect("answer lock") = Err(error);
    }
}

#[must_use]
pub fn text_table(lines: &[&[&str]]) -> Vec<SheetRow> {
    (1..)
        .zip(lines)
        .map(|(line, cells)| SheetRow {
            line,
            cells: cells
                .iter()
                .map(|cell| {
                    if cell.is_empty() {
                        SheetCell::Empty
                    } else {
                        SheetCell::Text((*cell).to_owned())
                    }
                })
                .collect(),
        })
        .collect()
}

impl SheetReader for FakeSheetReader {
    fn read(
        &self,
        _file_name: &str,
        _content_base64: &str,
    ) -> impl Future<Output = Result<Vec<SheetRow>, SheetError>> + Send {
        ready(self.answer.lock().expect("answer lock").clone())
    }
}
