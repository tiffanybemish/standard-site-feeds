use std::sync::LazyLock;

use anyhow::anyhow;
use regex::Regex;
use reqwest::Client;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use url::Url;

use crate::Error;

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct RecordCoords {
    pub(crate) did: String,
    pub(crate) collection: String,
    pub(crate) rkey: String
}

static AT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^at:\/\/([^/]+)\/([^/]+)\/([^/]+)$").unwrap()
});

impl RecordCoords {
    pub(crate) fn uri(&self) -> String {
        format!("at://{}/{}/{}", self.did, self.collection, self.rkey)
    }

    pub(crate) fn parse(s: &str) -> Result<RecordCoords, Error> {
        let captures = match AT_RE.captures(s) {
            Some(c) => c,
            None => return Err(Error::Simple(anyhow!("Not an atproto uri: {}", s)))
        };

        Ok(RecordCoords {
            did: captures.get(1).unwrap().as_str().to_owned(),
            collection: captures.get(2).unwrap().as_str().to_owned(),
            rkey: captures.get(3).unwrap().as_str().to_owned()
        })
    }
}

#[derive(Serialize, Deserialize, Debug)]
struct GetBacklinksResponse {
    records: Vec<RecordCoords>
}

pub(crate) fn make_client() -> Result<Client, Error> {
    Ok(Client::builder()
        .user_agent("standard-site-feeds by @tiffanybemish.dev")
        .build()?)
}

#[derive(Deserialize)]
#[serde(untagged)]
enum OrError<T> {
    Value {
        value: T
    },
    Error {
        error: String,
        message: String
    }
}

pub(crate) async fn get_record<T>(client: &Client, RecordCoords { did, collection, rkey }: &RecordCoords) -> Result<Option<T>, Error>
    where T: DeserializeOwned
{
    let result: OrError<T> = client.get(Url::parse_with_params(
        "https://slingshot.microcosm.blue/xrpc/com.atproto.repo.getRecord", [
            ("repo", did),
            ("collection", collection),
            ("rkey", rkey)
        ]
    )?).send().await?.json().await?;

    match result {
        OrError::Error { error, .. } if error == "RecordNotFound" => Ok(None),
        OrError::Value { value } => Ok(Some(value)),
        OrError::Error { message, .. } => Err(Error::Simple(anyhow!(message)))
    }
}

pub(crate) async fn get_recent_documents(client: &Client, did: &str, rkey: &str) -> Result<Vec<RecordCoords>, Error> {
    Ok(client.get(Url::parse_with_params(
        "https://constellation.microcosm.blue/xrpc/blue.microcosm.links.getBacklinks", [
            ("subject", format!("at://{}/site.standard.publication/{}", did, rkey)),
            ("source", "site.standard.document:site".to_owned()),
            ("limit", "16".to_owned())
        ]
    )?).send().await?.error_for_status()?.json::<GetBacklinksResponse>().await?.records)
}