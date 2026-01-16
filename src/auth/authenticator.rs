use reqwest::Client;
use std::env;
use std::error::Error;
use super::token::TokenResponse;

pub struct Authenticator {
    client_id: String,
    client_secret: String,
    redirect_uri: String,
    auth_url: String,
    token_url: String,
    http_client: Client,
}

impl Authenticator {
    pub fn new() -> Self {
        dotenvy::dotenv().ok();
        let app_key = env::var("SCHWAB_APP_KEY").expect("SCHWAB_APP_KEY missing.");
        let app_secret = env::var("SCHWAB_APP_SECRET").expect("SCHWAB_APP_SECRET missing.");
        let redirect_uri = String::from("https://developer.schwab.com/oauth2-redirect.html");
        let auth_url = String::from("https://api.schwabapi.com/v1/oauth/authorize?response_type=code&client_id={}&scope=readonly&redirect_uri={}");
        let token_url = String::from("https://api.schwabapi.com/v1/oauth/token");
        let callback_url = env::var("CALLBACK_URL").expect("CALLBACK_URL missing.");

        Authenticator {
        app_key,
        app_secret,
        redirect_uri,
        auth_url,
        token_url,
        http_client: Client::new(),
     }

    }

    pub fn get_authorization_url(&self) -> String {
        format!(
            "https://api.schwabapi.com/v1/oauth/authorize?response_type=code&client_id={}&scope=readonly&redirect_uri={}",
            self.app_key,
            self.redirect_uri
        )
    }

    pub fn exchange_code_for_token(&self, code: &str) -> Result<TokenResponse, Box<dyn Error>> {
        let form_data = [
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", &self.redirect_uri),
        ];

        let response = self.http_client
            .post(&self.token_url)
            .basic_auth(&self.app_key, Some(&self.app_secret))
            .form(&form_data)
            .send()?;

        let token_response: TokenResponse = response.json()?;
        Ok(token_response)
    }
}