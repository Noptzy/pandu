use super::{
    mail_host::is_private_host,
    parse,
    reader::Reader,
    secret::Secret,
    variables::{EMAIL_ALLOW_PLAIN_SMTP, EMAIL_API_KEY, EMAIL_API_URL, SMTP_URL},
};
use crate::email::smtp_target::SmtpTarget;

const PUBLIC_SMTP: &str =
    "must point at a loopback or private host, or set EMAIL_ALLOW_PLAIN_SMTP=true";
const TWO_TRANSPORTS: &str = "must be empty when EMAIL_API_URL or EMAIL_API_KEY is set";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmailConfig {
    Smtp { url: Secret },
    Http { api_url: Secret, api_key: Secret },
}

impl EmailConfig {
    pub fn read(reader: &mut Reader<'_>) -> Option<Self> {
        let smtp = reader.blankable(SMTP_URL, parse::smtp_url)?;
        let allow_plain = reader
            .blankable(EMAIL_ALLOW_PLAIN_SMTP, parse::flag)?
            .unwrap_or(false);
        match smtp {
            Some(url) => Self::smtp(reader, url, allow_plain),
            None => Self::http(reader),
        }
    }

    fn smtp(reader: &mut Reader<'_>, url: Secret, allow_plain: bool) -> Option<Self> {
        let private =
            SmtpTarget::parse(url.expose()).is_some_and(|target| is_private_host(&target.host));
        if !private && !allow_plain {
            return reader.reject(SMTP_URL, PUBLIC_SMTP);
        }
        for variable in [EMAIL_API_URL, EMAIL_API_KEY] {
            if reader.read(variable)?.into_secret().is_some() {
                return reader.reject(SMTP_URL, TWO_TRANSPORTS);
            }
        }
        Some(Self::Smtp { url })
    }

    fn http(reader: &mut Reader<'_>) -> Option<Self> {
        let api_url = reader.required(EMAIL_API_URL, parse::email_api_url);
        let api_key = reader.required(EMAIL_API_KEY, parse::api_key);
        Some(Self::Http {
            api_url: api_url?,
            api_key: api_key?,
        })
    }
}
