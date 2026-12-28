# sopi.dev

## 開発

```sh
mise trust
mise install
mise run setup
mise run dev
```

http://localhost:3000 で開きます。CSS・TypeScriptを変更した場合は `pnpm build` でアセットを作り直し、Axumを再起動します。アセットはRustのビルド時に埋め込みます。

`mise run check` で型、Lint、フォーマット、Rustのコンパイルを確認します。`mise run format` は Maud、Rust、フロントエンドを順番に整形します。GitHub APIの認証が必要な環境では、`GITHUB_TOKEN` をサーバーに設定します。Annictの視聴件数には、プロジェクト直下の `.env` に設定済みの `ANNICT_TOKEN` を使います。miseは起動時に `.env` を自動で読み込みます。

## Docker

```sh
docker build -t links .
docker run --rm --env-file .env -p 3000:3000 -v links-service-cache:/service-cache links
```

`rust:latest` をビルドに使い、`scratch` に実行ファイルとCA証明書を配置します。ビルド対象は `linux/amd64` と `linux/arm64` です。

外部サービスのデータは起動時に読み込み、起動後もバックグラウンドで更新します。Compose の名前付きボリュームに保存したデータは、コンテナ再作成後も再利用します。
