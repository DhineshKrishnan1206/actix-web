use http::Uri;

fn get_env(names: &[&str]) -> Option<String> {
    names.iter()
        .find_map(|name| std::env::var(name).ok())
}

fn get_env_uri(names: &[&str]) -> Option<Uri> {
    names.iter().find_map(|name| {
        std::env::var(name).ok().and_then(|val| {
            let normalized = normalize_proxy(&val);
            normalized.parse::<Uri>().ok()
        })
    })
}

fn normalize_proxy(raw: &str) -> String {
    if raw.starts_with("http://") || raw.starts_with("https://") {
        raw.to_string()
    } else {
        format!("http://{}", raw)
    }
}

#[derive(Debug, Clone)]
pub struct Proxy {
    pub http: Option<Uri>,
    pub https: Option<Uri>,
    pub no_proxy: Option<Vec<String>>,
}

pub fn get_proxy_config() -> Proxy {
    Proxy {
        http: get_env_uri(&["HTTP_PROXY", "http_proxy"]),
        https: get_env_uri(&["HTTPS_PROXY", "https_proxy"]),
        no_proxy: get_env(&["NO_PROXY", "no_proxy"])
            .map(|v| v.split(',').map(|s| s.trim().to_string()).collect()),
    }
}

impl Proxy {
    pub fn proxy_for_url(&self, uri: &Uri) -> Option<&Uri> {
        let host = uri.host()?;

        // 1. Check NO_PROXY
        if let Some(no_proxy_list) = &self.no_proxy {
            for bypass in no_proxy_list {
                if host == bypass || host.ends_with(&format!(".{}", bypass)) {
                    return None;
                }
            }
        }

        // 2. Select HTTP or HTTPS proxy
        match uri.scheme_str() {
            Some("https") => self.https.as_ref(),
            _ => self.http.as_ref(),
        }
    }
}