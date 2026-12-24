#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerMode {
    Model,
    Local,
}

impl AnswerMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Local => "local",
        }
    }

    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        [Self::Model, Self::Local]
            .into_iter()
            .find(|mode| mode.as_str() == code)
    }
}
