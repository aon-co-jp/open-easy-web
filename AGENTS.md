# open-easy-web AGENTS

## Cloudflare の動的DNS(2026-12-29 追加)

Cloudflare で管理している**自分のドメイン**の A / AAAA レコードを、現在のIPへ更新できます(ローカルモード)。無料ドメインは付きません。無料で始める場合は DuckDNS を使ってください。

1. Cloudflare で API トークンを作る(権限は対象ドメインの DNS 編集だけ。Global API Key は使わない)。
2. `OPEN_EASY_WEB_LOCAL_MODE=1` で起動し、`http://127.0.0.1:8090/_ddns/cloudflare` を開く。
3. ドメイン・名前・トークンを入れて「更新」。チェックを入れると、画面を開いている間だけ10分ごとに更新。

呼び出し口は `POST /open_easy_web.local.Dns/UpdateCloudflare`(`application/json`、`zone`・`name`・`token`・任意の `ip`)。トークンは保存もログ出力もしません。既存レコードは IP だけを変え、同じ名前のレコードが複数あるときは変更しません。ルーターのポート開放と HTTPS 化はしません。

**未対応**: Cloudflare Tunnel、サーバー側での自動更新(画面を閉じると止まる)、open-web-server 側の「簡単ドメイン設定」画面(DuckDNS のみ)。実際の Cloudflare アカウントでの確認は未実施(偽サーバーでの試験のみ)。

## Cloudflare dynamic DNS (added 2026-12-29)

Updates the A / AAAA record of **your own domain** on Cloudflare to your current IP (local mode). No free domain is provided; use DuckDNS if you want a free one.

1. Create a Cloudflare API token limited to DNS edit on that domain (do not use the Global API Key).
2. Start with `OPEN_EASY_WEB_LOCAL_MODE=1` and open `http://127.0.0.1:8090/_ddns/cloudflare`.
3. Enter zone, name and token, then press Update. With the checkbox on, it updates every 10 minutes while the page stays open.

Endpoint: `POST /open_easy_web.local.Dns/UpdateCloudflare` (`application/json`: `zone`, `name`, `token`, optional `ip`). The token is never stored or logged. Only the IP of an existing record is changed; nothing changes if several records share the name. It opens no router ports and adds no HTTPS.

**Not yet**: Cloudflare Tunnel, server-side auto-renewal (stops when the page is closed), the open-web-server "easy free domain" screen (DuckDNS only). Not verified against a real Cloudflare account (tested with a fake server only).
