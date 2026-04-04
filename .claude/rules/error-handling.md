# Error Handling Rules

globs: src/**/*.rs

## Philosophy

エラー型の設計を前倒しするな。
最初は全て `anyhow` で扱う。カスタムエラー型は具体的な要求（ユーザー向けメッセージの出し分け、リカバリ分岐など）が発生して初めて導入する。

## Rules

### 1. anyhow::Result をデフォルトで使う

関数の戻り値は `anyhow::Result<T>` を使う。

### 2. エラー伝播には context を付ける

`?` で伝播する際は `.context()` または `.with_context()` で文脈メッセージを付与する。
メッセージは「何をしようとして失敗したか」を書く。内部の原因ではなく操作の意図を書く。
```rust
// Good
let config = std::fs::read_to_string(&path)
    .with_context(|| format!("failed to read config file: {}", path.display()))?;

// Bad
let config = std::fs::read_to_string(&path)?;
```

### 3. bail! / ensure! を使う

条件チェックからのエラーは `anyhow::bail!` や `anyhow::ensure!` を使う。
```rust
ensure!(!items.is_empty(), "items must not be empty");
```

### 4. エラーメッセージは小文字始まり、ピリオドなし

Rust の慣習に従う。

- `"failed to read config file"` ✓
- `"Failed to read config file."` ✗
