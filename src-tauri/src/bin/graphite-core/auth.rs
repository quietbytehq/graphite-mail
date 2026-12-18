use std::env;
use std::fs;
use std::io::{self, Write};
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use subtle::ConstantTimeEq;

use crate::AppState;

const TOKEN_HEADER: &str = "x-graphite-token";
const COOKIE_NAME: &str = "graphite_token";

#[derive(Clone)]
pub(crate) struct Auth {
    token: String,
    authority: String,
    origin: String,
}

impl Auth {
    pub(crate) fn new(port: u16, token: String) -> Self {
        let authority = format!("127.0.0.1:{port}");
        let origin = format!("http://{authority}");
        Self {
            token,
            authority,
            origin,
        }
    }

    pub(crate) fn create(port: u16) -> anyhow::Result<Self> {
        #[cfg(windows)]
        const RUNTIME_DIR: &str = "LOCALAPPDATA";
        #[cfg(not(windows))]
        const RUNTIME_DIR: &str = "XDG_RUNTIME_DIR";

        let runtime_dir = env::var_os(RUNTIME_DIR)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .ok_or_else(|| anyhow::anyhow!("{RUNTIME_DIR} must name an absolute directory"))?;
        let directory = runtime_dir.join("graphite-core");
        let token = URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>());
        write_token(&directory, &token).map_err(|err| {
            anyhow::anyhow!("cannot write token in {}: {err}", directory.display())
        })?;
        Ok(Self::new(port, token))
    }

    fn matches(&self, candidate: &[u8]) -> bool {
        self.token.as_bytes().ct_eq(candidate).into()
    }

    fn authenticated(&self, headers: &HeaderMap) -> bool {
        headers
            .get_all(TOKEN_HEADER)
            .iter()
            .any(|value| self.matches(value.as_bytes()))
            || headers
                .get_all(header::COOKIE)
                .iter()
                .filter_map(|value| value.to_str().ok())
                .flat_map(|value| value.split(';'))
                .filter_map(|pair| pair.trim().split_once('='))
                .any(|(name, value)| name == COOKIE_NAME && self.matches(value.as_bytes()))
    }
}

fn write_token(directory: &Path, token: &str) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    match builder.create(directory) {
        Ok(()) => {}
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
        Err(err) => return Err(err),
    }

    let metadata = fs::symlink_metadata(directory)?;
    if !metadata.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a real directory",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;

        // The directory must prevent other users from replacing the token or its temporary file.
        if metadata.uid() != unsafe { libc::geteuid() } || metadata.mode() & 0o022 != 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "unsafe token directory permissions",
            ));
        }
    }

    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    file.write_all(token.as_bytes())?;
    file.persist(directory.join("token"))?;
    Ok(())
}

pub(crate) async fn require_token(
    State(auth): State<Auth>,
    request: Request,
    next: Next,
) -> Response {
    if !auth.authenticated(request.headers()) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    next.run(request).await
}

fn one_header_matches(
    headers: &HeaderMap,
    name: HeaderName,
    expected: &str,
    optional: bool,
) -> bool {
    let values = headers.get_all(name);
    let mut values = values.iter();
    match values.next() {
        Some(value) => value == expected && values.next().is_none(),
        None => optional,
    }
}

pub(crate) async fn bootstrap(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    let auth = state.auth;
    if peer.ip() != Ipv4Addr::LOCALHOST
        || !one_header_matches(&headers, header::HOST, &auth.authority, false)
        || !one_header_matches(&headers, header::ORIGIN, &auth.origin, true)
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let cookie = format!(
        "{COOKIE_NAME}={}; HttpOnly; SameSite=Strict; Path=/",
        auth.token
    );
    (
        StatusCode::NO_CONTENT,
        [
            (
                header::SET_COOKIE,
                HeaderValue::from_str(&cookie).expect("URL-safe token"),
            ),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_file_is_replaced_on_restart() {
        let runtime = tempfile::tempdir().unwrap();
        let directory = runtime.path().join("graphite-core");
        write_token(&directory, "first").unwrap();
        write_token(&directory, "second").unwrap();
        let path = directory.join("token");
        assert_eq!(fs::read_to_string(&path).unwrap(), "second");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        }
    }
}
