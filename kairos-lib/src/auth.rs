#[derive(Debug, Serialize, Deserialize)]
pub struct OauthUser {
    pub sub: String,
    pub name: String,
    pub email: String,
    pub picture: String,
}

use openidconnect::core::{
    CoreAuthDisplay, CoreClaimName, CoreClaimType, CoreClient, CoreClientAuthMethod, CoreGrantType,
    CoreIdTokenClaims, CoreIdTokenVerifier, CoreJsonWebKey, CoreJweContentEncryptionAlgorithm,
    CoreJweKeyManagementAlgorithm, CoreResponseMode, CoreResponseType, CoreRevocableToken,
    CoreSubjectIdentifierType,
};
use openidconnect::{
    AdditionalProviderMetadata, AuthenticationFlow, AuthorizationCode, ClientId, ClientSecret,
    CsrfToken, IssuerUrl, Nonce, OAuth2TokenResponse, ProviderMetadata, RedirectUrl, RevocationUrl,
    Scope,
};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tiny_http::{Response, Server};
use url::Url;

fn handle_error<T: std::error::Error>(fail: &T, msg: &'static str) {
    let mut err_msg = format!("ERROR: {}", msg);
    let mut cur_fail: Option<&dyn std::error::Error> = Some(fail);
    while let Some(cause) = cur_fail {
        err_msg += &format!("\n    caused by: {}", cause);
        cur_fail = cause.source();
    }
    println!("{}", err_msg);
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct RevocationEndpointProviderMetadata {
    revocation_endpoint: String,
}
impl AdditionalProviderMetadata for RevocationEndpointProviderMetadata {}
type GoogleProviderMetadata = ProviderMetadata<
    RevocationEndpointProviderMetadata,
    CoreAuthDisplay,
    CoreClientAuthMethod,
    CoreClaimName,
    CoreClaimType,
    CoreGrantType,
    CoreJweContentEncryptionAlgorithm,
    CoreJweKeyManagementAlgorithm,
    CoreJsonWebKey,
    CoreResponseMode,
    CoreResponseType,
    CoreSubjectIdentifierType,
>;

pub async fn login_user(
    client_id: &str,
    client_secret: &str,
    redirect_port: u16,
) -> Result<OauthUser, anyhow::Error> {
    // The redirect URI must match google cloud console value.
    let google_client_id = ClientId::new(client_id.to_string());
    let google_client_secret = ClientSecret::new(client_secret.to_string());
    let issuer_url =
        IssuerUrl::new("https://accounts.google.com".to_string()).unwrap_or_else(|err| {
            handle_error(&err, "Invalid issuer URL");
            unreachable!()
        });

    let redirect_uri = format!("http://localhost:{redirect_port}/callback");
    let http_client = openidconnect::reqwest::ClientBuilder::new()
        // Following redirects opens the client up to SSRF vulnerabilities.
        .redirect(openidconnect::reqwest::redirect::Policy::none())
        .build()
        .unwrap_or_else(|err| {
            handle_error(&err, "Failed to build HTTP client");
            unreachable!();
        });

    let provider_metadata: GoogleProviderMetadata =
        ProviderMetadata::discover_async(issuer_url, &http_client)
            .await
            .unwrap_or_else(|err| {
                handle_error(&err, "Failed to discover OpenID Provider");
                unreachable!();
            });

    let client = CoreClient::from_provider_metadata(
        provider_metadata,
        google_client_id,
        Some(google_client_secret),
    )
    .set_redirect_uri(RedirectUrl::new(redirect_uri).unwrap_or_else(|err| {
        handle_error(&err, "Invalid redirect URL");
        unreachable!();
    }));

    // Generate the authorization URL to which we'll redirect the user.
    let (authorize_url, _csrf_state, nonce) = client
        .authorize_url(
            AuthenticationFlow::<CoreResponseType>::AuthorizationCode,
            CsrfToken::new_random,
            Nonce::new_random,
        )
        // This example is requesting access to the "calendar" features and the user's profile.
        .add_scope(Scope::new("email".to_string()))
        .add_scope(Scope::new("profile".to_string()))
        .url();

    println!(
        "Please open the following URL in your browser:\n{}\n",
        authorize_url
    );

    open::that(authorize_url.as_str())?;
    let server = Server::http(format!("0.0.0.0:{}", redirect_port).as_str()).unwrap();
    println!("Listening on port {redirect_port} for the OAuth callback...");
    let mut auth_code: Option<String> = None;
    for request in server.incoming_requests() {
        let full_url = format!("http://localhost:{redirect_port}{}", request.url());
        let url = Url::parse(&full_url)?;
        if let Some((_, code)) = url.query_pairs().find(|(key, _)| key == "code") {
            auth_code = Some(code.to_string());
            let response =
                Response::from_string("Authentication successful! You can close this window.");
            request.respond(response)?;
            break;
        } else {
            let response = Response::from_string("Error: Missing 'code' parameter in the query.");
            request.respond(response)?;
        }
    }

    let code = AuthorizationCode::new(
        auth_code
            .ok_or("No authorization code received")
            .map_err(|e| anyhow::anyhow!(e))?,
    );
    println!("Google returned the following code:\n{}\n", code.secret());

    // Exchange the code with a token.
    let token_response = client
        .exchange_code(code)
        .unwrap_or_else(|err| {
            handle_error(&err, "No user info endpoint");
            unreachable!();
        })
        .request_async(&http_client)
        .await
        .unwrap_or_else(|err| {
            handle_error(&err, "Failed to contact token endpoint");
            unreachable!();
        });

    println!(
        "Google returned access token:\n{}\n",
        token_response.access_token().secret()
    );
    println!("Google returned scopes: {:?}", token_response.scopes());

    let id_token_verifier: CoreIdTokenVerifier = client.id_token_verifier();
    let id_token_claims: &CoreIdTokenClaims = token_response
        .extra_fields()
        .id_token()
        .expect("Server did not return an ID token")
        .claims(&id_token_verifier, &nonce)
        .unwrap_or_else(|err| {
            handle_error(&err, "Failed to verify ID token");
            unreachable!();
        });
    println!("Google returned ID token: {:?}", id_token_claims);

    // Fetch the user info from Google
    let user_info_url = "https://www.googleapis.com/oauth2/v3/userinfo";
    let client = Client::new();
    let access_token = token_response.access_token().secret();
    let response = client
        .get(user_info_url)
        .bearer_auth(access_token)
        .send()
        .await?;
    let oauth_user: OauthUser = response.json().await?;
    //TODO: maybe i should also send the access token to the server and server should verify it
    //before logging the user in

    println!("User Info: {:?}", oauth_user);

    Ok(oauth_user)
}
