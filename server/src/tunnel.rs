//! ローカルモードの常駐処理: Cloudflare の DNS 自動更新と Cloudflare Tunnel。
//!
//! - トークンはメモリだけに持つ(再起動後も続けるには環境変数で渡す)。
//! - Tunnel は利用者が入れた `cloudflared` を起動する。このソフトは実行ファイルを取得しない。
//!   トークンは引数に出さず、子プロセスの環境変数 `TUNNEL_TOKEN` で渡す。

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use crate::cloudflare::UpdateRequest;

const INTERVAL: Duration = Duration::from_secs(5 * 60);

fn tasks() -> &'static Mutex<HashMap<String, tokio::task::JoinHandle<()>>> {
    static T: OnceLock<Mutex<HashMap<String, tokio::task::JoinHandle<()>>>> = OnceLock::new();
    T.get_or_init(Default::default)
}

fn child() -> &'static Mutex<Option<tokio::process::Child>> {
    static C: OnceLock<Mutex<Option<tokio::process::Child>>> = OnceLock::new();
    C.get_or_init(Default::default)
}

/// 画面を閉じても5分ごとに更新する。同じ名前の古い処理は置き換える。`req` が `None` なら停止。
pub fn set_auto_update(name: &str, req: Option<UpdateRequest>) {
    let mut map = tasks().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(old) = map.remove(name) {
        old.abort();
    }
    let Some(req) = req else { return };
    if map.len() >= 20 {
        tracing::warn!("auto update limit (20) reached");
        return;
    }
    map.insert(
        name.to_string(),
        tokio::spawn(async move {
            let Ok(client) = reqwest::Client::builder().timeout(Duration::from_secs(10)).build() else { return };
            loop {
                if let Err(e) = crate::cloudflare::update(crate::cloudflare::API, &client, &req).await {
                    tracing::warn!("Cloudflare auto update failed for {}: {e}", req.name);
                }
                tokio::time::sleep(INTERVAL).await;
            }
        }),
    );
}

pub fn auto_update_count() -> usize {
    tasks().lock().unwrap_or_else(|e| e.into_inner()).len()
}

pub fn tunnel_running() -> bool {
    let mut guard = child().lock().unwrap_or_else(|e| e.into_inner());
    guard.as_mut().is_some_and(|c| matches!(c.try_wait(), Ok(None)))
}

pub fn stop_tunnel() {
    // kill_on_drop により、取り出して捨てると終了する。
    child().lock().unwrap_or_else(|e| e.into_inner()).take();
}

fn command(program: &str, token: &str) -> tokio::process::Command {
    let mut cmd = tokio::process::Command::new(program);
    cmd.args(["tunnel", "--no-autoupdate", "run"]).env("TUNNEL_TOKEN", token).kill_on_drop(true);
    cmd
}

pub fn start_tunnel(token: &str) -> Result<(), String> {
    let token = token.trim();
    if token.is_empty() || !token.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("invalid tunnel token / トンネルのトークンが違います".to_string());
    }
    let program = std::env::var("OPEN_EASY_WEB_CLOUDFLARED").unwrap_or_else(|_| "cloudflared".to_string());
    stop_tunnel();
    let spawned = command(&program, token)
        .spawn()
        .map_err(|e| format!("could not start cloudflared (install it first) / cloudflared を起動できません(先にインストールしてください): {e}"))?;
    *child().lock().unwrap_or_else(|e| e.into_inner()) = Some(spawned);
    Ok(())
}

/// 起動時: 環境変数があれば自動更新と Tunnel を始める。
pub fn start_from_env() {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
    if let (Some(zone), Some(name), Some(token)) =
        (var("OPEN_EASY_WEB_CF_ZONE"), var("OPEN_EASY_WEB_CF_NAME"), var("OPEN_EASY_WEB_CF_TOKEN"))
    {
        set_auto_update(&name.clone(), Some(UpdateRequest { zone, name, token, ip: None, auto: None }));
    }
    if let Some(token) = var("OPEN_EASY_WEB_TUNNEL_TOKEN") {
        if let Err(e) = start_tunnel(&token) {
            tracing::warn!("{e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_goes_to_the_environment_not_the_arguments() {
        let cmd = command("cloudflared", "secret");
        let cmd = cmd.as_std();
        assert!(cmd.get_args().all(|a| a != "secret"));
        assert!(cmd.get_envs().any(|(k, v)| k == "TUNNEL_TOKEN" && v.is_some_and(|v| v == "secret")));
    }

    #[test]
    fn rejects_bad_tokens() {
        assert!(start_tunnel("  ").is_err());
        assert!(start_tunnel("a b").is_err());
    }
}
