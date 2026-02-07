use std::env;
use anyhow::Result;

#[derive(Clone, Debug)]
pub struct Config {
    pub api_base: String,
    pub access_token: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let api_base = env::var("CLOUDREVE_API_BASE")
            .or_else(|_| env::var("CLOUDREVE_BASE_URL"))
            .unwrap_or_else(|_| "http://localhost:5212".to_string());

        let access_token = env::var("CLOUDREVE_ACCESS_TOKEN").ok();

        Ok(Config {
            api_base,
            access_token,
        })
    }
}