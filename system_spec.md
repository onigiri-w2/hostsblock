# system_spec.md

## 権限モデル

setuidバイナリ方式を採用する。

- バイナリはroot所有・setuidビット設定済み
- 一般ユーザーが実行すると、プロセスはroot権限で動作する
- adminパスワード入力は不要

### パーミッション

```
-rws--x--x  root  wheel  shutout
```

| パーミッション | 意味 |
|---|---|
| `rws` (owner=root) | root は読み書き実行可 + setuid |
| `--x` (group/others) | 実行のみ可。読み取り・書き換え不可 |

---

## 初回セットアップ（adminで1回だけ実行）

```sh
sudo chown root:wheel shutout
sudo chmod 4711 shutout
sudo mv shutout /usr/local/bin/shutout

# /etc/hosts に shutout 領域を追加
echo "# -- BEGIN shutout -- #" | sudo tee -a /etc/hosts
echo "# -- END shutout -- #" | sudo tee -a /etc/hosts
```

---

## CLI インターフェース

```
shutout <domain> [domain2 domain3 ...]
```

- 引数: ブロックしたいドメインを1件以上スペース区切りで渡す
- 追記先: `/etc/hosts`
- 追記フォーマット: `127.0.0.1 <domain>` + `::1 <domain>`（IPv4とIPv6両方）

### 実行例

```sh
shutout youtube.com
shutout youtube.com twitch.tv www.twitch.tv
shutout https://youtube.com/watch?v=xxx   # → youtube.com として追記
```

---

## shutout 領域

`/etc/hosts` 内に shutout 専用の領域を設ける。shutout はこの領域のみを読み書きする。

### マーカー

```
# -- BEGIN shutout -- #
# -- END shutout -- #
```

- マーカー行は**完全一致**のみ有効。スペース・大文字小文字の違い等は一切許容しない。
- 初回セットアップ時に admin が手動で追記する（下記セットアップ手順参照）。

### 領域内のフォーマット

エントリは必ず以下の2行セットが連続する形式のみ許容する。

```
127.0.0.1 <domain>
::1 <domain>
```

- 2行セット以外のもの（1行だけ、順序が違う、空行、コメント等）は不正とみなす。

### 整合性チェック（起動時）

以下のいずれかに該当する場合、エラーを出力して終了する（exit 1）。

| ケース |
|---|
| BEGIN・END マーカーが両方ない |
| どちらか片方しかない、または順序が逆 |
| 領域内のエントリが2行セット以外 |

---

## 処理フローイメージ

```
1. 引数の存在チェック（0件ならusage表示して終了）
2. /etc/hosts の shutout 領域の整合性チェック（異常なら即エラー終了）
3. 各引数のURL正規化（scheme・pathがあればドメイン部分を抽出）
4. 全ドメインのバリデーション（1件でも不正 → 全件中断）
5. shutout 領域内の現在のエントリを読み込み
6. 重複チェック（既存エントリと照合）
7. 追記（END マーカーの直前に全件まとめて書き込み）
```

原子性の担保: バリデーション・重複チェックを書き込み前に完了させる。

---

## URL正規化仕様

引数にschemeまたはpathが含まれる場合、ドメイン部分のみを抽出する。

- `https://youtube.com/watch?v=xxx` → `youtube.com`
- `http://www.twitch.tv/` → `www.twitch.tv`
- `ftp://example.com:8080/path` → `example.com`
- `youtube.com` → そのまま（正規化不要）

判定ルール: `://` を含む場合はURL形式とみなし、scheme除去後に最初の `/` 以降を切り捨てる。ポート番号（`:8080` など）も除去する。

---

## バリデーション仕様

以下の条件をすべて満たすものを正当なドメインとする。

- 使用可能文字: 英数字、ハイフン（`-`）、ドット（`.`）
- ラベル（ドット区切りの各部分）が1文字以上
- ドットで始まらない・終わらない
- ハイフンがラベルの先頭・末尾にない
- 全体の長さ: 253文字以内

拒否するもの: 改行文字、スペース、スラッシュ、その他記号、IPアドレス形式。

---

## 出力仕様

### 通常実行時

ドメインごとに結果を1行ずつ表示し、最後に集計を出す。
ドメイン名カラムは最長ドメインの幅に合わせて動的にパディングする。

```
youtube.com    skipped
twitch.tv      added
www.twitch.tv  added

2 domains added.
```

重複のみのケース：

```
youtube.com    skipped
twitch.tv      skipped

nothing added.
```

### エラー仕様

| ケース | 終了コード | メッセージ |
|---|---|---|
| 引数なし | 1 | `usage: shutout <domain> [...]` |
| 不正なドメイン形式 | 1 | `invalid domain: <input>` |
| /etc/hosts への書き込み失敗 | 1 | `failed to write: <error>` |

メッセージの文言・見た目は実装時に決める。stderrに出力する。

---

## 実装言語

**Rust** を採用する。

- setuidバイナリとして動作可能（単一バイナリで依存なし）
- macOSのみターゲット、クロスコンパイル不要
- 文字列処理・ファイルI/Oが標準ライブラリで完結
- Goと異なりランタイムがスレッドを事前起動しないため、setuid関連syscallを明示的に呼ぶ場合も安全

---


## スコープ外（実装しない）

- 削除・編集・一覧表示
- ブロック済みドメインのファイル管理
- アンインストーラー
