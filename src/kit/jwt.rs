use chrono::{Duration, Local};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sidecar::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(bound(deserialize = "T: DeserializeOwned", serialize = "T: Serialize"))]
pub struct Claims<T>
where
    T: Serialize + DeserializeOwned,
{
    pub sub: String,
    pub exp: i64,
    pub nbf: i64,
    pub data: T,
}

impl<T> Default for Claims<T>
where
    T: Serialize + DeserializeOwned + Default,
{
    fn default() -> Self {
        Self {
            sub: String::new(),
            exp: 0,
            nbf: 0,
            data: T::default(),
        }
    }
}

pub fn generate_with_hmac_key<T>(
    hmac_key: impl AsRef<[u8]>,
    valid_duration: Duration,
    id: &str,
    data: T,
) -> Result<(String, i64)>
where
    T: Serialize + DeserializeOwned,
{
    let now = Local::now();
    let exp_time = now + valid_duration;

    let claims = Claims {
        sub: id.to_string(),
        exp: exp_time.timestamp(),
        nbf: now.timestamp(),
        data,
    };

    let header = Header::new(Algorithm::HS256);
    let key = EncodingKey::from_secret(hmac_key.as_ref())?;
    let token = encode(&header, &claims, &key)?;

    Ok((token, exp_time.timestamp()))
}

pub fn parse_with_hmac_key<T>(hmac_key: impl AsRef<[u8]>, token: &str) -> Result<(String, T)>
where
    T: Clone + Serialize + DeserializeOwned,
{
    let validation = Validation::new(Algorithm::HS256);
    let key = DecodingKey::from_secret(hmac_key.as_ref())?;
    let token_data = decode::<Claims<T>>(token, &key, &validation)?;
    Ok((token_data.claims.sub.clone(), token_data.claims.data))
}

#[cfg(test)]
mod tests {
    use jsonwebtoken::errors::{Error, ErrorKind};

    use super::*;

    const SECRET: [u8; 32] = [42; 32];

    #[test]
    fn hmac_jwt_round_trips() {
        let (token, _) = generate_with_hmac_key(SECRET, Duration::minutes(5), "user", 42).unwrap();

        let (id, data) = parse_with_hmac_key::<i32>(SECRET, &token).unwrap();

        assert_eq!(id, "user");
        assert_eq!(data, 42);
    }

    #[test]
    fn empty_hmac_key_returns_invalid_key_format() {
        let (token, _) = generate_with_hmac_key(SECRET, Duration::minutes(5), "user", 42).unwrap();

        let signing_error =
            generate_with_hmac_key(b"", Duration::minutes(5), "user", 42).unwrap_err();
        let verification_error = parse_with_hmac_key::<i32>(b"", &token).unwrap_err();

        for error in [signing_error, verification_error] {
            assert!(matches!(
                error.downcast_ref::<Error>().map(Error::kind),
                Some(ErrorKind::InvalidKeyFormat)
            ));
        }
    }
}
