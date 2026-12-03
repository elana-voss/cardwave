//! The guards of every route: `origin_guard` (a name that is not `localhost` or a
//! numeric address, a browser's foreign `Origin`) and `own_pages_only`.

use std::net::IpAddr;

use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

/// Rejects requests sent to a name other than `localhost` or a numeric address,
/// so a page whose name was made to lead here (DNS rebinding) is refused, and
/// browser requests whose `Origin` differs from the `Host` they were sent to,
/// so a page from another site cannot drive the server (cross-site requests and
/// sockets). It guards every route, current and future. Clients that send no
/// `Origin` (curl, native apps, same-origin GETs) pass that second check.
pub(crate) async fn origin_guard(req: Request, next: Next) -> Response {
    let headers = req.headers();
    let host = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");
    let name = host_name(host);
    if !host.is_empty()
        && !name.eq_ignore_ascii_case("localhost")
        && name.parse::<IpAddr>().is_err()
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    if let Some(origin) = headers.get(header::ORIGIN) {
        let authority = origin.to_str().ok().and_then(|o| {
            o.strip_prefix("http://")
                .or_else(|| o.strip_prefix("https://"))
        });
        if !authority.is_some_and(|a| a.eq_ignore_ascii_case(host)) {
            return StatusCode::FORBIDDEN.into_response();
        }
    }
    next.run(req).await
}

/// The name or address of a `Host` header, without its port or brackets.
pub(crate) fn host_name(host: &str) -> &str {
    match host.strip_prefix('[') {
        Some(rest) => rest.split(']').next().unwrap_or(""),
        None => host.split(':').next().unwrap_or(""),
    }
}

/// Keeps the API and the socket to the server's own pages. A browser sends no
/// `Origin` with a picture or script that another site's page embeds, but it says
/// where the request comes from. Clients that say nothing pass.
pub(crate) async fn own_pages_only(req: Request, next: Next) -> Response {
    let from = req
        .headers()
        .get("sec-fetch-site")
        .and_then(|site| site.to_str().ok());
    if from.is_some_and(|site| site != "same-origin" && site != "none") {
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(req).await
}
