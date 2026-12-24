use pandu_domain::business::BusinessName;
use pandu_domain::user::{Email, Password, PersonName};

use super::commands::RegisterCommand;
use super::error::{AuthError, InvalidInput};

pub struct RegistrationInput {
    pub name: PersonName,
    pub email: Email,
    pub password: Password,
    pub business_name: BusinessName,
}

impl RegistrationInput {
    pub fn parse(command: &RegisterCommand) -> Result<Self, AuthError> {
        let name = PersonName::parse(&command.name).map_err(InvalidInput::from);
        let email = Email::parse(&command.email).map_err(InvalidInput::from);
        let password = Password::parse(&command.password).map_err(InvalidInput::from);
        let business_name = BusinessName::parse(&command.business_name).map_err(InvalidInput::from);
        match (name, email, password, business_name) {
            (Ok(name), Ok(email), Ok(password), Ok(business_name)) => Ok(Self {
                name,
                email,
                password,
                business_name,
            }),
            (name, email, password, business_name) => Err(AuthError::InvalidInput(
                [name.err(), email.err(), password.err(), business_name.err()]
                    .into_iter()
                    .flatten()
                    .collect(),
            )),
        }
    }
}
