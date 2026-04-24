use worker::{
    event, Context, Env, Fetch, Headers, Method, Request, RequestInit, RequestRedirect, Response,
    Result,
};
use url::Url;

const USER_AGENT: &str = "Mozilla/5.0 (Cloudflare Workers)";
const ALLOWED_HOSTS: [&str; 3] = ["www.bilibili.com", "bilibili.com", "m.bilibili.com"];

#[event(fetch)]
async fn fetch(req: Request, _env: Env, _ctx: Context) -> Result<Response> {
    handle_request(req).await
}

async fn handle_request(req: Request) -> Result<Response> {
    let Some(path) = normalize_path(&req.path()) else {
        return Response::error("Missing path", 400);
    };

    let upstream = build_upstream_request(&path)?;
    let upstream_resp = Fetch::Request(upstream).send().await?;
    let Some(location) = upstream_resp.headers().get("Location")? else {
        return Response::error("Upstream missing Location", 502);
    };

    let cleaned_url = match sanitize_location(req, &location) {
        Ok(url) => url,
        Err(SanitizeError::InvalidLocationUrl) => {
            return Response::error("Invalid Location URL", 502);
        }
        Err(SanitizeError::ForbiddenRedirectHost) => {
            return Response::error("Forbidden redirect host", 502);
        }
    };

    build_redirect_response(cleaned_url.as_str())
}

fn build_upstream_request(path: &str) -> Result<Request> {
    let headers = Headers::new();
    headers.set("User-Agent", USER_AGENT)?;

    let mut init = RequestInit::new();
    init.with_method(Method::Get)
        .with_redirect(RequestRedirect::Manual)
        .with_headers(headers);

    Request::new_with_init(&build_upstream_url(path), &init)
}

fn normalize_path(path: &str) -> Option<String> {
    let path = path.trim_matches('/').to_string();
    if path.is_empty() {
        None
    } else {
        Some(path)
    }
}

fn sanitize_location(req: Request, location: &str) -> std::result::Result<String, SanitizeError> {
    let base = req.url().map_err(|_| SanitizeError::InvalidLocationUrl)?;
    sanitize_location_from_base(&base, location)
}

fn build_upstream_url(path: &str) -> String {
    format!("https://b23.tv/{path}")
}

fn sanitize_location_from_base(
    base: &Url,
    location: &str,
) -> std::result::Result<String, SanitizeError> {
    let mut loc_url = base
        .join(location)
        .map_err(|_| SanitizeError::InvalidLocationUrl)?;

    sanitize_url(&mut loc_url)?;
    Ok(loc_url.into())
}

fn sanitize_url(loc_url: &mut Url) -> std::result::Result<(), SanitizeError> {
    if !ALLOWED_HOSTS.contains(&loc_url.host_str().unwrap_or_default()) {
        return Err(SanitizeError::ForbiddenRedirectHost);
    }

    let p: Option<String> = loc_url
        .query_pairs()
        .find(|(key, _)| key == "p")
        .map(|(_, value)| value.into_owned());
    let t: Option<String> = loc_url
        .query_pairs()
        .find(|(key, _)| key == "t")
        .map(|(_, value)| value.into_owned());
    let start_progress: Option<String> = loc_url
        .query_pairs()
        .find(|(key, _)| key == "start_progress")
        .map(|(_, value)| value.into_owned());

    loc_url.set_query(None);
    {
        let mut pairs = loc_url.query_pairs_mut();
        if let Some(value) = p {
            pairs.append_pair("p", &value);
        }
        if let Some(value) = t {
            pairs.append_pair("t", &value);
        }
        if let Some(value) = start_progress.filter(|value: &String| value.len() > 3) {
            let split_at = value.len() - 3;
            let seconds = format!("{}.{}", &value[..split_at], &value[split_at..]);
            pairs.append_pair("t", &seconds);
        }
    }
    if matches!(loc_url.query(), Some("")) {
        loc_url.set_query(None);
    }

    Ok(())
}

#[derive(Debug)]
enum SanitizeError {
    InvalidLocationUrl,
    ForbiddenRedirectHost,
}

fn build_redirect_response(location: &str) -> Result<Response> {
    let mut resp = Response::empty()?.with_status(302);
    resp.headers_mut().set("Location", location)?;
    resp.headers_mut().set("Cache-Control", "no-store")?;
    Ok(resp)
}

#[cfg(test)]
mod tests;
