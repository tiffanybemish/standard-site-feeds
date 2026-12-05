use std::{env, fmt::{Display, Formatter}};

use anyhow::anyhow;
use atom_syndication::{CategoryBuilder, EntryBuilder, FeedBuilder, LinkBuilder, PersonBuilder};
use axum::{Router, ServiceExt, body::Body, extract::Path, http::StatusCode, response::{Html, IntoResponse, Response}, routing::get};
use log::{LevelFilter, error, info};
use opml::{Head, OPML, Outline};
use regex::Regex;
use reqwest::{Client};
use rsky_identity::{IdResolver, types::IdentityResolverOpts};
use serde::Deserialize;
use tower_http::normalize_path::NormalizePathLayer;
use tower_layer::Layer;
use url::Url;

use crate::{lexica::{AppBskyActorProfile, SiteStandardDocument, SiteStandardGraphSubscription, SiteStandardPublication}, microcosm::{RecordCoords, get_recent_documents, get_record, make_client}};

mod lexica;
mod microcosm;

fn id_resolver() -> IdResolver {
    IdResolver::new(IdentityResolverOpts {
        plc_url: Some("https://plc.directory".to_string()),
        did_cache: None,
        timeout: None,
        backup_nameservers: None,
    })
}

async fn get_display_name(client: &Client, did: &str) -> Result<String, Error> {
    let profile: Option<AppBskyActorProfile> = get_record(client, &RecordCoords {
        did: did.to_owned(),
        collection: "app.bsky.actor.profile".to_owned(),
        rkey: "self".to_owned()
    }).await?;

    if let Some(name) = profile.and_then(|p| p.display_name) {
        return Ok(name);
    }

    let mut resolver = id_resolver();

    let doc = resolver.did.resolve_no_cache(did).await?;

    let pattern = Regex::new(r"^at:\/\/(([a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?\.)+[a-zA-Z]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)$").unwrap();

    if let Some(doc) = doc && let Some(also_known_as) = doc.also_known_as {
        let handle = also_known_as.iter().find_map(|item| {
            let (_, [id]) = pattern.captures(item)?.extract();
            Some(id)
        });
        if let Some(handle) = handle {
            let handle = handle.to_owned();
            if let Some(resolved_did) = resolver.handle.resolve(&handle).await? && resolved_did == did {
                return Ok(format!("@{}", handle))
            }
        }
    }

    Ok(did.to_owned())
}

#[axum::debug_handler]
async fn get_feed(Path((did, rkey)): Path<(String, String)>) -> Result<Response, Error> {
    let client = make_client()?;

    let site_coords = RecordCoords {
        did: did.clone(),
        rkey: rkey.clone(),
        collection: "site.standard.publication".to_owned()
    };
    let site: SiteStandardPublication = match get_record(&client, &site_coords).await? {
        Some(site) => site,
        None => return Err(Error::Status(StatusCode::NOT_FOUND))
    };

    let display_name = get_display_name(&client, &did).await?;

    let mut feed = FeedBuilder::default();
    feed
        .id(site_coords.uri())
        .link(LinkBuilder::default()
            .href(site.url.as_str())
            .rel("alternate")
            .mime_type(Some("text/html".to_owned()))
            .build())
        .title(site.name)
        .subtitle(site.description.map(|s| s.into()))
        .icon(site.icon.map(|blob| format!("https://cdn.bsky.app/img/avatar_thumbnail/plain/{}/{}", did, blob.blob_ref)))
        .author(PersonBuilder::default().name(display_name.clone()).build());

    let clean_url = if let Some(s) = site.url.as_str().strip_suffix("/") { s } else { site.url.as_str() };

    let documents = get_recent_documents(&client, &did, &rkey).await?;

    let mut last_updated = None;
    for document in documents {
        if let Some::<SiteStandardDocument>(contents) = get_record(&client, &document).await? && let Some(path) = contents.path {
            if let None = last_updated {
                last_updated = Some(contents.published_at);
            }
            if let Some(t) = last_updated && contents.published_at > t {
                last_updated = Some(contents.published_at);
            }
            if let Some(up) = contents.updated_at && let Some(t) = last_updated && up > t {
                last_updated = Some(up);
            }

            let mut entry = EntryBuilder::default();
            entry.id(document.uri());
            entry.link(LinkBuilder::default()
                .href(format!("{}{}", clean_url, &path))
                .rel("alternate")
                .mime_type(Some("text/html".to_owned()))
                .build()
            );
            entry.published(Some(contents.published_at.into()));
            entry.updated(contents.updated_at.unwrap_or(contents.published_at));
            entry.title(contents.title);
            entry.summary(contents.description.map(|s| s.into()));
            entry.author(PersonBuilder::default().name(display_name.clone()).build());

            if let Some(contributors) = contents.contributors {
                for contributor in contributors {
                    let name = if let Some(n) = contributor.display_name { n } else {
                        get_display_name(&client, &did).await?
                    };
                    entry.contributor(PersonBuilder::default().name(name).build());
                }
            }

            if let Some(tags) = contents.tags {
                for tag in tags {
                    entry.category(CategoryBuilder::default().term(tag).build());
                }
            }

            feed.entry(entry.build());
        }
    }
    if let Some(up) = last_updated {
        feed.updated(up);
    }

    Ok(Response::builder()
        .header("Content-Type", "application/atom+xml")
        .body(Body::from(feed.build().write_to(Vec::new())?))?
    )
}

#[axum::debug_handler]
async fn get_subscriptions(Path(did): Path<String>) -> Result<Response, Error> {
    let resolver = id_resolver();
    let data = match resolver.did.resolve_no_cache(&did).await? {
        Some(data) => data,
        None => return Err(Error::Status(StatusCode::NOT_FOUND))
    };

    let pds = match data.service.unwrap_or_default().into_iter()
        .find(|service| service.r#type == "AtprotoPersonalDataServer" && service.id.ends_with("#atproto_pds")) {
        Some(pds) => pds,
        None => return Err(Error::Status(StatusCode::NOT_FOUND))
    }.service_endpoint;

    let client = make_client()?;

    let subscriptions = client.get(Url::parse_with_params(&format!("{}/xrpc/com.atproto.repo.listRecords", pds), [
        ("repo", did.as_str()),
        ("collection", "site.standard.graph.subscription"),
        ("limit", "100")
    ])?).send().await?.error_for_status()?.json::<RecordList<SiteStandardGraphSubscription>>().await?.records;

    let mut opml = OPML::default();

    let host = env::var("STANDARD_SITE_FEEDS_BASEURL").ok().unwrap_or("http://localhost:6473/".to_owned());
    let clean_host = if let Some(s) = host.as_str().strip_suffix("/") { s } else { host.as_str() };

    for subscription in subscriptions {
        let coords = RecordCoords::parse(&subscription.value.publication)?;
        let site: SiteStandardPublication = get_record(&client, &coords).await?.ok_or_else(|| anyhow!("Could not find publication: {}", coords.uri()))?;
        let mut outline = Outline::default();
        outline.text = site.name.clone();
        outline.title = Some(site.name);
        outline.description = site.description;
        outline.html_url = Some(site.url.to_string());
        outline.xml_url = Some(format!("{}/feed/{}/{}", clean_host, coords.did, coords.rkey));
        opml.body.outlines.push(outline);
    }

    let mut head = Head::default();
    let display_name = get_display_name(&client, &did).await?;
    head.title = Some(format!("standard.site subscriptions for {}", display_name));
    opml.head = Some(head);

    let mut writer = Vec::new();
    opml.to_writer(&mut writer)?;

    Ok(Response::builder()
        .header("Content-Type", "application/xml")
        .body(Body::from(writer))?
    )
}

#[derive(Deserialize)]
struct RecordList<T> {
    records: Vec<WithValue<T>>
}

#[derive(Deserialize)]
struct WithValue<T> {
    value: T
}

static INDEX_HTML: &str = include_str!("../index.html");

async fn get_index() -> Html<& 'static str> {
    Html(INDEX_HTML)
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    env_logger::Builder::from_default_env()
        .filter_level(LevelFilter::Warn)
        .filter_module("standard_site_feeds", LevelFilter::Info)
        .format_timestamp(None)
        .init();

    let app = Router::new()
        .route("/feed/{did}/{rkey}", get(get_feed))
        .route("/subscriptions/{did}", get(get_subscriptions))
        .route("/", get(get_index));

    let middleware = NormalizePathLayer::trim_trailing_slash();
    let app = middleware.layer(app);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", 6473)).await.unwrap();
    info!("Listening at http://localhost:6473");
    axum::serve(listener, ServiceExt::<axum::extract::Request>::into_make_service(app)).await?;
    Ok(())
}

#[derive(Debug)]
pub(crate) enum Error {
    Simple(anyhow::Error),
    Status(StatusCode)
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match &self {
            Error::Simple(e) => std::fmt::Display::fmt(e, f),
            Error::Status(s) => std::fmt::Display::fmt(s, f)
        }
    }
}

impl<T> From<T> for Error
where
    T: Into<anyhow::Error>,
{
    fn from(t: T) -> Self {
        Error::Simple(t.into())
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        match self {
            Error::Simple(e) => {
                error!("{}", e);
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            },
            Error::Status(s) => s.into_response()
        }
    }
}
