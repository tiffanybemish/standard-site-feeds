use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer};
use url::Url;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct AppBskyActorProfileType();
impl TryFrom<String> for AppBskyActorProfileType { type Error = String; fn try_from(value: String) -> Result<Self, Self::Error> {
    const EXPECT: &str = "app.bsky.actor.profile";
    if value == EXPECT { Ok(Default::default()) } else { Err(format!("Expected {}", EXPECT)) }
}}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AppBskyActorProfile {
    #[serde(rename = "$type")]
    pub(crate) kind: AppBskyActorProfileType,
    pub(crate) display_name: Option<String>
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct SiteStandardGraphSubscriptionType();
impl TryFrom<String> for SiteStandardGraphSubscriptionType { type Error = String; fn try_from(value: String) -> Result<Self, Self::Error> {
    const EXPECT: &str = "site.standard.graph.subscription";
    if value == EXPECT { Ok(Default::default()) } else { Err(format!("Expected {}", EXPECT)) }
}}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SiteStandardGraphSubscription {
    #[serde(rename = "$type")]
    pub(crate) kind: SiteStandardGraphSubscriptionType,
    pub(crate) publication: String
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct SiteStandardDocumentType();
impl TryFrom<String> for SiteStandardDocumentType { type Error = String; fn try_from(value: String) -> Result<Self, Self::Error> {
    const EXPECT: &str = "site.standard.document";
    if value == EXPECT { Ok(Default::default()) } else { Err(format!("Expected {}", EXPECT)) }
}}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SiteStandardDocument {
    #[serde(rename = "$type")]
    pub(crate) kind: SiteStandardDocumentType,
    pub(crate) site: String,
    pub(crate) title: String,
    pub(crate) published_at: DateTime<Utc>,
    pub(crate) path: Option<String>,
    pub(crate) description: Option<String>,
    pub(crate) cover_image: Option<Blob>,
    pub(crate) tags: Option<Vec<String>>,
    pub(crate) contributors: Option<Vec<Contributor>>,
    pub(crate) updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Contributor {
    pub(crate) did: String,
    pub(crate) role: Option<String>,
    pub(crate) display_name: Option<String>
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct SiteStandardPublicationType();
impl TryFrom<String> for SiteStandardPublicationType { type Error = String; fn try_from(value: String) -> Result<Self, Self::Error> {
    const EXPECT: &str = "site.standard.publication";
    if value == EXPECT { Ok(Default::default()) } else { Err(format!("Expected {}", EXPECT)) }
}}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SiteStandardPublication {
    #[serde(rename = "$type")]
    pub(crate) kind: SiteStandardPublicationType,
    pub(crate) url: Url,
    pub(crate) name: String,
    pub(crate) description: Option<String>,
    pub(crate) icon: Option<Blob>,
    pub(crate) basic_theme: Option<BasicTheme>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct BasicThemeType();
impl TryFrom<String> for BasicThemeType { type Error = String; fn try_from(value: String) -> Result<Self, Self::Error> {
    const EXPECT: &str = "site.standard.theme.basic";
    if value == EXPECT { Ok(Default::default()) } else { Err(format!("Expected {}", EXPECT)) }
}}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BasicTheme {
    #[serde(rename = "$type")]
    pub(crate) kind: BasicThemeType,
    pub(crate) background: BasicThemeRgb,
    pub(crate) foreground: BasicThemeRgb,
    pub(crate) accent: BasicThemeRgb,
    pub(crate) accent_foreground: BasicThemeRgb,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct BasicThemeRgbType();
impl TryFrom<String> for BasicThemeRgbType { type Error = String; fn try_from(value: String) -> Result<Self, Self::Error> {
    const EXPECT: &str = "site.standard.theme.color#rgb";
    if value == EXPECT { Ok(Default::default()) } else { Err(format!("Expected {}", EXPECT)) }
}}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BasicThemeRgb {
    #[serde(rename = "$type")]
    pub(crate) kind: BasicThemeRgbType,
    pub(crate) r: u8,
    pub(crate) g: u8,
    pub(crate) b: u8
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct BlobType();
impl TryFrom<String> for BlobType { type Error = String; fn try_from(value: String) -> Result<Self, Self::Error> {
    const EXPECT: &str = "blob";
    if value == EXPECT { Ok(Default::default()) } else { Err(format!("Expected {}", EXPECT)) }
}}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Blob {
    #[serde(rename = "$type")]
    pub(crate) kind: BlobType,
    pub(crate) mime_type: String,
    pub(crate) size: u32,
    #[serde(deserialize_with = "link_as_ref", rename = "ref")]
    pub(crate) blob_ref: String,
}

fn link_as_ref<'de, D>(deserializer: D) -> Result<String, D::Error>
    where
        D: Deserializer<'de>
{
    #[derive(Deserialize)]
    struct BlobLink {
        #[serde(rename = "$link")]
        link: String
    }

    BlobLink::deserialize(deserializer).map(|it| it.link)
}
