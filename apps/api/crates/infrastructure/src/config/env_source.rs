use std::{
    collections::HashMap,
    env::{self, VarError},
    hash::BuildHasher,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvValue {
    Missing,
    NotUnicode,
    Text(String),
}

pub trait EnvSource {
    fn read(&self, name: &str) -> EnvValue;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ProcessEnv;

impl EnvSource for ProcessEnv {
    fn read(&self, name: &str) -> EnvValue {
        match env::var(name) {
            Ok(text) => EnvValue::Text(text),
            Err(VarError::NotPresent) => EnvValue::Missing,
            Err(VarError::NotUnicode(_)) => EnvValue::NotUnicode,
        }
    }
}

impl<S: BuildHasher> EnvSource for HashMap<String, String, S> {
    fn read(&self, name: &str) -> EnvValue {
        self.get(name)
            .map_or(EnvValue::Missing, |text| EnvValue::Text(text.clone()))
    }
}
