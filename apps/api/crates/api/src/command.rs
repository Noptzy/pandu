use thiserror::Error;

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Serve,
    Health,
    OpenApi,
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error("unknown command `{0}`, expected no argument, `health` or `openapi`")]
pub struct UnknownCommand(String);

impl Command {
    pub fn parse(argument: Option<&str>) -> Result<Self, UnknownCommand> {
        match argument {
            None => Ok(Self::Serve),
            Some("health") => Ok(Self::Health),
            Some("openapi") => Ok(Self::OpenApi),
            Some(other) => Err(UnknownCommand(other.to_owned())),
        }
    }
}
