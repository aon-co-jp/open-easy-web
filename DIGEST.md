# open-easy-web DIGEST

## Cloudflare の動的DNS(2026-12-29 追加)

Cloudflare で管理している**自分のドメイン**の A / AAAA レコードを、現在のIPへ更新できます(ローカルモード)。無料ドメインは付きません。無料で始める場合は DuckDNS を使ってください。

1. Cloudflare で API トークンを作る(権限は対象ドメインの DNS 編集だけ。Global API Key は使わない)。
2. `OPEN_EASY_WEB_LOCAL_MODE=1` で起動し、`http://127.0.0.1:8090/_ddns/cloudflare` を開く。
3. ドメイン・名前・トークンを入れて「更新」。チェックを入れると、画面を開いている間だけ10分ごとに更新。

呼び出し口は `POST /open_easy_web.local.Dns/UpdateCloudflare`(`application/json`、`zone`・`name`・`token`・任意の `ip`)。トークンは保存もログ出力もしません。既存レコードは IP だけを変え、同じ名前のレコードが複数あるときは変更しません。ルーターのポート開放と HTTPS 化はしません。

**追加対応(2026-12-29)**: (1) 画面を閉じても5分ごとに自動更新(チェックを入れた場合。再起動後も続けるには環境変数 `OPEN_EASY_WEB_CF_ZONE`・`_CF_NAME`・`_CF_TOKEN`)。(2) Cloudflare Tunnel の開始・停止(`cloudflared` は各自で導入。`OPEN_EASY_WEB_TUNNEL_TOKEN` で起動時に開始)。(3) 「簡単ドメイン設定」画面で Cloudflare の名前とトークンも登録可能(更新対応版の open-web-server が必要)。管理画面はこの PC から直接開いたときだけ使えます。実際の Cloudflare アカウントでは未確認。

## Cloudflare dynamic DNS (added 2026-12-29)

Updates the A / AAAA record of **your own domain** on Cloudflare to your current IP (local mode). No free domain is provided; use DuckDNS if you want a free one.

1. Create a Cloudflare API token limited to DNS edit on that domain (do not use the Global API Key).
2. Start with `OPEN_EASY_WEB_LOCAL_MODE=1` and open `http://127.0.0.1:8090/_ddns/cloudflare`.
3. Enter zone, name and token, then press Update. With the checkbox on, it updates every 10 minutes while the page stays open.

Endpoint: `POST /open_easy_web.local.Dns/UpdateCloudflare` (`application/json`: `zone`, `name`, `token`, optional `ip`). The token is never stored or logged. Only the IP of an existing record is changed; nothing changes if several records share the name. It opens no router ports and adds no HTTPS.

**Added (2026-12-29)**: (1) auto-update every 5 minutes after the page is closed (when checked; to survive restarts set `OPEN_EASY_WEB_CF_ZONE`, `_CF_NAME`, `_CF_TOKEN`). (2) Start/stop Cloudflare Tunnel (install `cloudflared` yourself; `OPEN_EASY_WEB_TUNNEL_TOKEN` starts it at launch). (3) The "easy domain setup" screen also accepts a Cloudflare name and token (needs the updated open-web-server). Admin pages work only when opened directly on this PC. Not verified with a real Cloudflare account.
