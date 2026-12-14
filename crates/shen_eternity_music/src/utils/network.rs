use reqwest::Error;

static USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 10; SM-G981B) AppleWebKit/537.36";

pub async fn get_data_bytes(url: &str) -> Result<Vec<u8>, Error> {
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()?;
    let res = client.get(url).send().await?.error_for_status()?;
    Ok(res.bytes().await?.to_vec())
}
