use crate::domain::error::DomainError;

#[derive(Clone)]
pub struct AuthToken {
    access_token: String,
    refresh_token: String,
    expires_in: i64,
}

impl AuthToken {
    pub fn new(
        access_token: String,
        refresh_token: String,
        expires_in: i64,
    ) -> Result<Self, DomainError> {
        if access_token.is_empty() {
            return Err(DomainError::TokenMissing);
        }
        Ok(Self {
            access_token,
            refresh_token,
            expires_in,
        })
    }

    pub fn access_token(&self) -> &str {
        &self.access_token
    }

    pub fn refresh_token(&self) -> &str {
        &self.refresh_token
    }

    pub fn expires_in(&self) -> i64 {
        self.expires_in
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_token_new_with_valid_token_succeeds() {
        let token = AuthToken::new("access_abc".into(), "refresh_xyz".into(), 3600);
        assert!(token.is_ok());
        assert_eq!(token.unwrap().access_token(), "access_abc");
    }

    #[test]
    fn auth_token_new_with_empty_access_token_returns_error() {
        let result = AuthToken::new("".into(), "refresh".into(), 3600);
        assert!(matches!(result, Err(DomainError::TokenMissing)));
    }

    #[test]
    fn auth_token_accessors_return_stored_values() {
        let token = AuthToken::new("a".into(), "r".into(), 900).unwrap();
        assert_eq!(token.access_token(), "a");
        assert_eq!(token.refresh_token(), "r");
        assert_eq!(token.expires_in(), 900);
    }
}
