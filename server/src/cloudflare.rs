//! Cloudflare DNS を使う動的DNS(自分のドメインの A / AAAA レコードを現在のIPへ更新する)。
//!
//! - Cloudflare は無料ドメインを配らない。Cloudflare で管理している自分のドメインが必要。
//! - API トークン(権限は対象ゾーンの DNS 編集だけ)はリクエストごとに受け取り、ディスクに保存せず、ログにも出さない。
//! - ルーターのポートは開けない。HTTPS 終端もしない(DuckDNS と同じ)。
//! - 呼び出しは Connect の単純呼び出し(`POST` + `application/json`)。

use std::net::IpAddr;

use serde_json::{json, Value};

pub const API: &str = "https://api.cloudflare.com/client/v4";

#[derive(serde::Deserialize)]
pub struct UpdateRequest {
    /// Cloudflare で管理しているドメイン(例: example.com)。
    pub zone: String,
    /// 更新する名前(例: home.example.com)。ゾーン名そのものも可。
    pub name: String,
    pub token: String,
    /// 省略時は現在の IPv4 を調べる。IPv6 を渡すと AAAA を更新する。
    #[serde(default)]
    pub ip: Option<String>,
    /// true: この後もサーバー側で5分ごとに更新する。false: 止める。省略: 変えない。
    #[serde(default)]
    pub auto: Option<bool>,
}

fn valid_host(s: &str) -> bool {
    s.len() <= 253
        && s.contains('.')
        && s.split('.').all(|l| !l.is_empty() && l.len() <= 63 && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'))
}

/// 入力を整えて調べる。戻り値は (ゾーン, 名前)。
pub fn check_names(zone: &str, name: &str) -> Result<(String, String), &'static str> {
    let zone = zone.trim().trim_end_matches('.').to_ascii_lowercase();
    let name = name.trim().trim_end_matches('.').to_ascii_lowercase();
    if !valid_host(&zone) || !valid_host(&name) {
        return Err("zone and name must be domain names / zone と name はドメイン名で指定してください");
    }
    if name != zone && !name.ends_with(&format!(".{zone}")) {
        return Err("name must belong to zone / name は zone の中の名前にしてください");
    }
    Ok((zone, name))
}

async fn current_ipv4(client: &reqwest::Client) -> Result<IpAddr, String> {
    // IPv4 のアドレス宛てにつなぐので、返る ip= も IPv4 になる。
    let text = client
        .get("https://1.1.1.1/cdn-cgi/trace")
        .send()
        .await
        .map_err(|e| format!("IP lookup failed / IPを調べられませんでした: {}", e.without_url()))?
        .text()
        .await
        .map_err(|e| format!("IP lookup failed: {}", e.without_url()))?;
    text.lines()
        .find_map(|l| l.strip_prefix("ip="))
        .and_then(|s| s.trim().parse().ok())
        .ok_or_else(|| "IP lookup returned no address / IPが返りませんでした".to_string())
}

/// Cloudflare API を呼び、`success` の応答から `result` を返す。
async fn call(req: reqwest::RequestBuilder, token: &str) -> Result<Value, String> {
    let resp = req
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| format!("could not reach Cloudflare / Cloudflareへ接続できませんでした: {}", e.without_url()))?;
    let status = resp.status().as_u16();
    let bytes = resp.bytes().await.map_err(|e| format!("Cloudflare: {}", e.without_url()))?;
    let v: Value = crate::json_in::parse_with_limit(&bytes, 1 << 20).map_err(|e| format!("Cloudflare HTTP {status}: {e}"))?;
    result_of(status, v)
}

fn result_of(status: u16, v: Value) -> Result<Value, String> {
    if v["success"].as_bool() == Some(true) {
        return Ok(v["result"].clone());
    }
    let msg = v["errors"][0]["message"].as_str().unwrap_or("unknown error");
    Err(format!("Cloudflare HTTP {status}: {msg}"))
}

fn id_of(v: &Value) -> Option<&str> {
    v["id"].as_str().filter(|s| !s.is_empty() && s.len() <= 32 && s.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// レコードを作成または更新する。戻り値は応答の本文。
pub async fn update(api: &str, client: &reqwest::Client, req: &UpdateRequest) -> Result<Value, String> {
    let (zone, name) = check_names(&req.zone, &req.name)?;
    let token = req.token.trim();
    if token.is_empty() {
        return Err("token is required / token は必須です".to_string());
    }
    let ip: IpAddr = match req.ip.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => s.parse().map_err(|_| "invalid ip / IPの形式が違います".to_string())?,
        None => current_ipv4(client).await?,
    };
    let kind = if ip.is_ipv4() { "A" } else { "AAAA" };
    let ip = ip.to_string();

    // zone と name は check_names で文字を限っているので、そのままクエリに入れられる。
    let zones = call(client.get(format!("{api}/zones?name={zone}")), token).await?;
    let zone_id = id_of(&zones[0])
        .ok_or("zone not found (check the token scope) / ゾーンが見つかりません(トークンの対象を確認)")?;
    let records_url = format!("{api}/zones/{zone_id}/dns_records");
    let records = call(client.get(format!("{records_url}?type={kind}&name={name}")), token).await?;
    let records = records.as_array().ok_or("unexpected response from Cloudflare")?;

    let action = match records.as_slice() {
        [] => {
            let body = json!({"type": kind, "name": name, "content": ip, "ttl": 1, "proxied": false});
            call(client.post(&records_url).json(&body), token).await?;
            "created"
        }
        [record] if record["content"].as_str() == Some(ip.as_str()) => "unchanged",
        [record] => {
            let id = id_of(record).ok_or("unexpected record id")?;
            // content だけを変える(プロキシ設定や TTL は利用者の設定を残す)。
            call(client.patch(format!("{records_url}/{id}")).json(&json!({"content": ip})), token).await?;
            "updated"
        }
        _ => return Err("several records share this name; fix them in Cloudflare first / 同じ名前のレコードが複数あるため変更しません".to_string()),
    };
    Ok(json!({"ok": true, "action": action, "type": kind, "name": name, "ip": ip}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_must_stay_inside_the_zone() {
        assert_eq!(check_names("Example.com.", " home.example.com").unwrap(), ("example.com".into(), "home.example.com".into()));
        assert!(check_names("example.com", "example.com").is_ok());
        assert!(check_names("example.com", "evilexample.com").is_err());
        assert!(check_names("example.com", "a.example.com&type=TXT").is_err());
        assert!(check_names("com", "com").is_err());
    }

    #[test]
    fn cloudflare_errors_are_reported() {
        let e = result_of(403, json!({"success": false, "errors": [{"message": "Invalid API token"}]})).unwrap_err();
        assert!(e.contains("403") && e.contains("Invalid API token"));
    }

    /// 偽の Cloudflare を立てて、作成 → 変更なし → 更新 の順を実 HTTP で確かめる。
    #[tokio::test]
    async fn creates_then_keeps_then_updates_a_record() {
        use bytes::Bytes;
        use http_body_util::{BodyExt, Full};
        use hyper::{body::Incoming, service::service_fn, Method, Request, Response};
        use std::sync::{Arc, Mutex};

        let record: Arc<Mutex<Option<String>>> = Arc::default();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let api = format!("http://{}", listener.local_addr().unwrap());
        let state = record.clone();
        tokio::spawn(async move {
            loop {
                let (stream, _) = listener.accept().await.unwrap();
                let state = state.clone();
                tokio::spawn(async move {
                    let svc = service_fn(move |req: Request<Incoming>| {
                        let state = state.clone();
                        async move {
                            assert_eq!(req.headers()["authorization"], "Bearer t");
                            let path = req.uri().path().to_string();
                            let method = req.method().clone();
                            let body = req.into_body().collect().await.unwrap().to_bytes();
                            let result = if path == "/zones" {
                                json!([{"id": "z1"}])
                            } else if method == Method::GET {
                                match &*state.lock().unwrap() {
                                    Some(ip) => json!([{"id": "r1", "content": ip}]),
                                    None => json!([]),
                                }
                            } else {
                                let v: Value = serde_json::from_slice(&body).unwrap();
                                *state.lock().unwrap() = v["content"].as_str().map(String::from);
                                json!({"id": "r1"})
                            };
                            let out = json!({"success": true, "result": result}).to_string();
                            Ok::<_, std::convert::Infallible>(Response::new(Full::new(Bytes::from(out))))
                        }
                    });
                    let io = hyper_util::rt::TokioIo::new(stream);
                    let _ = hyper::server::conn::http1::Builder::new().serve_connection(io, svc).await;
                });
            }
        });

        let client = reqwest::Client::new();
        let mut req = UpdateRequest { zone: "example.com".into(), name: "home.example.com".into(), token: "t".into(), ip: Some("203.0.113.5".into()), auto: None };
        assert_eq!(update(&api, &client, &req).await.unwrap()["action"], "created");
        assert_eq!(update(&api, &client, &req).await.unwrap()["action"], "unchanged");
        req.ip = Some("203.0.113.6".into());
        assert_eq!(update(&api, &client, &req).await.unwrap()["action"], "updated");
        assert_eq!(record.lock().unwrap().as_deref(), Some("203.0.113.6"));
    }
}
