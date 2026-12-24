use pandu_domain::session::SessionToken;

pub struct RegisterCommand {
    pub name: String,
    pub email: String,
    pub password: String,
    pub business_name: String,
    pub client_ip: String,
}

pub struct LoginCommand {
    pub email: String,
    pub password: String,
    pub client_ip: String,
    pub previous_sessions: Vec<SessionToken>,
}

pub struct ForgotPasswordCommand {
    pub email: String,
    pub client_ip: String,
}

pub struct ResetPasswordCommand {
    pub token: String,
    pub password: String,
    pub client_ip: String,
}
