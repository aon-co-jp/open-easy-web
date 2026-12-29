{"message":"Not Found","documentation_url":"https://docs.github.com/rest/repos/contents#get-repository-content","status":"404"}
## Versionless API の方針 / Versionless API policy (2026-11-25)
**日本語**: このリポジトリのAPIは **Versionless**(URL・パッケージ名に `v1` 等を付けず、互換性を壊さず足すだけで進化させる)。欄は足すだけ・足す欄は省略可能・知らない欄は無視・名前変更は新名を足して旧を非推奨に(期限は既定で6か月以上、使用0を確認してから削除)・enumは未知の値を許容・安全上の緊急修正は例外。既存の `.v1` は呼び出し側を壊さないよう当面残し、版なしの別名を追加して段階的に畳む。詳細・出典は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md) 末尾。適用はこれから順に行う。
**English**: This repository's APIs are **Versionless**: no `v1` in URLs or package names; evolve by adding only, without breaking compatibility. Only add fields, new fields are optional, ignore unknown fields, rename by adding the new name and deprecating the old (default deadline 6 months or more, remove only after confirming zero use), tolerate unknown enum values, emergency security fixes are the exception. Existing `.v1` names stay for now so callers do not break; a versionless alias is added and `.v1` is retired in stages. Details and sources: the end of [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). Rollout is step by step.

## API 方針: REST 全廃・gRPC / Connect へ
**日本語**: このリポジトリでは **REST API を新規に作らない**。ブラウザ・`curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`)、サービス間は **gRPC / gRPC-web**。GraphQL は読み取り専用。既存の REST は触るときに移し、移したら旧経路は消す。JSON は RJSON(`from_str_secure` / `parse_secure`)で読む。例外は相手の規格が形を決めるもの(ACME、OAuth/OIDC のコールバック、第三者の Webhook、ヘルスチェック、静的ファイル、OTLP)のみ。迷ったら Connect。正本は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md)。
**English**: This repository **does not add new REST APIs**. APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`); service-to-service calls use **gRPC / gRPC-web**. GraphQL is read-only. Existing REST is migrated when touched and the old route is removed. Read JSON with RJSON (`from_str_secure` / `parse_secure`). Exceptions are only shapes dictated by someone else's standard (ACME, OAuth/OIDC callbacks, third-party webhooks, health checks, static files, OTLP). When in doubt, use Connect. Source of truth: the link above.

## 完成まで作り切る方針 / Finish everything policy (2026-11-27)
**日本語**: 全リポジトリで、**未確認は自動で確認し、未実施は実施し、未了は完成させる**(確認を求めず進める)。使用頻度が低いと判断される機能や、**1から作り直す大規模開発になる内容でも、やめずに最後まで開発・TEST・DEBUGする**(別の方式で済ませない、後回しにしない)。進め方: 調査(英語・日本語の検索とGitHub) → 設計 → 実装 → 実機/実データで確認 → 失敗は原因を直して再試験 → README・CLAUDE・PORTING・POLICY を日英で更新 → push。「できた」と書くのは実測した範囲だけ、確認できなかった所は「未確認」と正直に書く。例外(確認を取る): 元に戻せない削除、秘密の公開、所有者の認証・決済・実機操作が要るもの、利用者のシステム設定の変更。
**English**: In every repository, **verify what is unverified, do what is not yet done, and finish what is unfinished** automatically, without asking. Even features that look rarely used, or work that means **a large rewrite from scratch, are developed, tested and debugged to the end** (no substituting another approach, no postponing). Method: research (English and Japanese search plus GitHub) -> design -> implement -> verify on real devices or data -> fix causes and retest on failure -> update README, CLAUDE, PORTING and POLICY in Japanese and English -> push. Write "done" only for what was measured, and say "unverified" honestly for the rest. Exceptions that still need confirmation: irreversible deletions, publishing secrets, anything needing the owner's authentication, payment or real-device actions, and changes to the user's system settings.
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
