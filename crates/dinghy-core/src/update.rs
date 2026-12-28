//! "Check for updates": asks GitHub which BitDinghy is the newest, when the person presses the
//! button. **Never by itself**: BitDinghy has no automatic update check, and this downloads and
//! installs nothing.
//!
//! GitHub's "latest release" address answers with a redirect to that release's own page, whose
//! address ends in its version (`.../releases/tag/v0.2.0`). BitDinghy reads the version from there
//! and doesn't follow the redirect, so there is no page or file from the internet to take apart.
//! GitHub sees what any website sees: the computer's internet address, and that a program called
//! BitDinghy asked. Not which version it is, and nothing about the downloads.

use std::time::Duration;

use reqwest::header::LOCATION;

use crate::error::{Error, Result};

/// The newest release's page, for people (it redirects to that release) and for the question.
pub const NEWEST_RELEASE_PAGE: &str = "https://github.com/Jack113/BitDinghy/releases/latest";

/// How the address of a release's own page starts; its version tag follows.
const RELEASE_TAG_PAGE: &str = "https://github.com/Jack113/BitDinghy/releases/tag/";

/// How long the answer may take.
const TIME_LIMIT: Duration = Duration::from_secs(15);

/// A version number like 0.2.0, in an order that makes sense (0.10.0 is newer than 0.9.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u32, u32, u32);

impl Version {
    /// Reads "0.2.0" or "v0.2.0". Anything else (a test release, extra words) is `None`.
    pub fn parse(text: &str) -> Option<Version> {
        let text = text.strip_prefix('v').unwrap_or(text);
        let mut parts = text.split('.').map(|part| {
            let digits = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
            digits.then(|| part.parse::<u32>().ok()).flatten()
        });
        let version = Version(parts.next()??, parts.next()??, parts.next()??);
        parts.next().is_none().then_some(version)
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// The answer to "is there a newer BitDinghy?".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// This is the newest one (or an even newer one that isn't released yet).
    Newest,
    /// This newer version is out.
    Newer(Version),
}

/// Asks GitHub whether a newer BitDinghy is out. Only call this when the person asks for it.
pub async fn check() -> Result<Answer> {
    let this_one = Version::parse(crate::VERSION)
        .ok_or_else(|| Error::Update("This BitDinghy has no ordinary version number.".into()))?;
    ask(NEWEST_RELEASE_PAGE, true, this_one).await
}

async fn ask(page: &str, https_only: bool, this_one: Version) -> Result<Answer> {
    let failed = |error: reqwest::Error| {
        let reason = if error.is_timeout() {
            format!("no answer within {} seconds", TIME_LIMIT.as_secs())
        } else if error.is_connect() {
            "no connection; are you online?".to_string()
        } else {
            error.to_string()
        };
        Error::Update(format!(
            "BitDinghy couldn't ask GitHub for the newest version ({reason})."
        ))
    };
    let response = reqwest::Client::builder()
        .https_only(https_only)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(TIME_LIMIT)
        .user_agent(crate::APP_NAME)
        .build()
        .map_err(failed)?
        .get(page)
        .send()
        .await
        .map_err(failed)?;
    let newest = response
        .headers()
        .get(LOCATION)
        .and_then(|address| address.to_str().ok())
        .and_then(newest_in)
        .ok_or_else(|| {
            Error::Update(format!(
                "GitHub's answer had no version in it ({}). The releases page shows the newest \
                 one.",
                response.status()
            ))
        })?;
    Ok(if newest > this_one {
        Answer::Newer(newest)
    } else {
        Answer::Newest
    })
}

/// The version in the address of a release's page. Only BitDinghy's own releases count.
fn newest_in(address: &str) -> Option<Version> {
    Version::parse(address.strip_prefix(RELEASE_TAG_PAGE)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn versions_are_read_and_put_in_order() {
        let version = |text| Version::parse(text).unwrap();
        assert_eq!(version("v0.2.0"), Version(0, 2, 0));
        assert!(version("0.10.0") > version("0.9.9"));
        assert!(version("1.0.0") > version("0.99.99"));
        assert_eq!(version("v0.2.0").to_string(), "0.2.0");
        for odd in [
            "",
            "v",
            "0.2",
            "0.2.0.1",
            "0.2.0-beta",
            "vv0.2.0",
            "0.+2.0",
            "0..0",
            "a.b.c",
            "99999999999.0.0",
        ] {
            assert_eq!(Version::parse(odd), None, "{odd}");
        }
        assert!(
            Version::parse(crate::VERSION).is_some(),
            "this BitDinghy's own version can be compared"
        );
    }

    #[test]
    fn only_bitdinghys_own_release_pages_count() {
        assert_eq!(
            newest_in("https://github.com/Jack113/BitDinghy/releases/tag/v0.3.1"),
            Some(Version(0, 3, 1))
        );
        for other in [
            "https://github.com/someone/else/releases/tag/v9.0.0",
            "https://example.org/Jack113/BitDinghy/releases/tag/v9.0.0",
            "https://github.com/Jack113/BitDinghy/releases/tag/v9.0.0/../../x",
            "https://github.com/Jack113/BitDinghy/releases",
        ] {
            assert_eq!(newest_in(other), None, "{other}");
        }
    }

    /// A pretend GitHub on this computer that gives one answer.
    async fn pretend_github(answer: &'static str) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let page = format!("http://{}/releases/latest", listener.local_addr().unwrap());
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = vec![0u8; 4096];
            let read = stream.read(&mut request).await.unwrap();
            // It never says which version asks.
            let request = String::from_utf8_lossy(&request[..read]).to_string();
            assert!(!request.contains(crate::VERSION), "{request}");
            stream.write_all(answer.as_bytes()).await.unwrap();
        });
        page
    }

    #[tokio::test]
    async fn a_newer_release_is_found_without_following_the_redirect() {
        const TO_020: &str = "HTTP/1.1 302 Found\r\nLocation: https://github.com/Jack113/BitDinghy/releases/tag/v0.2.0\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let page = pretend_github(TO_020).await;
        assert_eq!(
            ask(&page, false, Version(0, 1, 0)).await.unwrap(),
            Answer::Newer(Version(0, 2, 0))
        );
        for this_one in [Version(0, 2, 0), Version(0, 3, 0)] {
            let page = pretend_github(TO_020).await;
            assert_eq!(ask(&page, false, this_one).await.unwrap(), Answer::Newest);
        }
    }

    #[tokio::test]
    async fn an_answer_without_a_version_is_explained() {
        let page = pretend_github(
            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        )
        .await;
        let error = ask(&page, false, Version(0, 1, 0)).await.unwrap_err();
        assert!(error.to_string().contains("404"), "{error}");
    }

    #[tokio::test]
    async fn no_connection_is_explained_and_plain_http_is_refused() {
        // A port nobody listens on.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let page = format!("http://{}/", listener.local_addr().unwrap());
        drop(listener);
        let error = ask(&page, false, Version(0, 1, 0)).await.unwrap_err();
        assert!(error.to_string().contains("are you online"), "{error}");
        assert!(ask(&page, true, Version(0, 1, 0)).await.is_err());
        assert!(NEWEST_RELEASE_PAGE.starts_with("https://"));
    }
}
