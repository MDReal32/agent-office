/// What GitHub's sign-in page needs to send the browser back with a code.
#[derive(Debug, Clone)]
pub struct GithubAuthorizeRequest<'a> {
    pub client_id: &'a str,
    pub redirect_uri: &'a str,
    pub state: &'a str,
    pub code_challenge: &'a str,
}
