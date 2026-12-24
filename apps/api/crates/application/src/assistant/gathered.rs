use pandu_domain::conversation::PlanRow;

use super::events::MapEffect;
use super::tool::ToolOutput;
use crate::approval::ApprovalView;

#[derive(Debug, Default)]
pub struct Gathered {
    pub approvals: Vec<ApprovalView>,
    pub answers: Vec<String>,
    pub map: Option<MapEffect>,
    pub production: Vec<PlanRow>,
}

impl Gathered {
    pub fn show(&mut self, map: &MapEffect) {
        self.map = Some(map.clone().after(self.map.take()));
    }

    pub fn absorb(&mut self, output: &ToolOutput) {
        for view in &output.approvals {
            if self.approvals.iter().all(|known| known.id != view.id) {
                self.approvals.push(view.clone());
            }
        }
        if !output.answer.is_empty() && !self.answers.contains(&output.answer) {
            self.answers.push(output.answer.clone());
        }
        if !output.production.is_empty() {
            self.production.clone_from(&output.production);
        }
    }
}
