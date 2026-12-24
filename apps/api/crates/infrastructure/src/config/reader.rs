use super::{
    env_source::{EnvSource, EnvValue},
    error::{ConfigError, ConfigIssue, Problem},
    secret::Secret,
};

pub enum Field {
    Absent,
    Blank,
    Text(String),
}

impl Field {
    #[must_use]
    pub fn into_secret(self) -> Option<Secret> {
        match self {
            Self::Text(text) => Some(Secret::new(text)),
            Self::Absent | Self::Blank => None,
        }
    }
}

pub struct Reader<'a> {
    source: &'a dyn EnvSource,
    issues: Vec<ConfigIssue>,
}

impl<'a> Reader<'a> {
    #[must_use]
    pub fn new(source: &'a dyn EnvSource) -> Self {
        Self {
            source,
            issues: Vec::new(),
        }
    }

    #[must_use]
    pub fn into_error(self) -> ConfigError {
        ConfigError::new(self.issues)
    }

    pub fn reject<T>(&mut self, variable: &'static str, expected: &'static str) -> Option<T> {
        self.fail(variable, Problem::Invalid(expected))
    }

    pub fn read(&mut self, variable: &'static str) -> Option<Field> {
        match self.source.read(variable) {
            EnvValue::Missing => Some(Field::Absent),
            EnvValue::NotUnicode => self.fail(variable, Problem::NotUnicode),
            EnvValue::Text(text) if text.trim().is_empty() => Some(Field::Blank),
            EnvValue::Text(text) => Some(Field::Text(text)),
        }
    }

    pub fn required<T>(
        &mut self,
        variable: &'static str,
        parse: impl Fn(&str) -> Result<T, &'static str>,
    ) -> Option<T> {
        match self.read(variable)? {
            Field::Absent => self.fail(variable, Problem::Missing),
            Field::Blank => self.fail(variable, Problem::Empty),
            Field::Text(text) => self.parsed(variable, &text, parse),
        }
    }

    pub fn defaulted<T>(
        &mut self,
        variable: &'static str,
        default: T,
        parse: impl Fn(&str) -> Result<T, &'static str>,
    ) -> Option<T> {
        match self.read(variable)? {
            Field::Absent => Some(default),
            Field::Blank => self.fail(variable, Problem::Empty),
            Field::Text(text) => self.parsed(variable, &text, parse),
        }
    }

    pub fn optional<T>(
        &mut self,
        variable: &'static str,
        parse: impl Fn(&str) -> Result<T, &'static str>,
    ) -> Option<Option<T>> {
        match self.read(variable)? {
            Field::Absent => Some(None),
            Field::Blank => self.fail(variable, Problem::Empty),
            Field::Text(text) => self.parsed(variable, &text, parse).map(Some),
        }
    }

    pub fn blankable<T>(
        &mut self,
        variable: &'static str,
        parse: impl Fn(&str) -> Result<T, &'static str>,
    ) -> Option<Option<T>> {
        match self.read(variable)? {
            Field::Absent | Field::Blank => Some(None),
            Field::Text(text) => self.parsed(variable, &text, parse).map(Some),
        }
    }

    fn parsed<T>(
        &mut self,
        variable: &'static str,
        text: &str,
        parse: impl Fn(&str) -> Result<T, &'static str>,
    ) -> Option<T> {
        match parse(text) {
            Ok(value) => Some(value),
            Err(expected) => self.fail(variable, Problem::Invalid(expected)),
        }
    }

    fn fail<T>(&mut self, variable: &'static str, problem: Problem) -> Option<T> {
        self.issues.push(ConfigIssue { variable, problem });
        None
    }
}
