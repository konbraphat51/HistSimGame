# HistSimGame

> 英語版（正）: [README.md](./README.md)

実際の世界地図の上で遊ぶグランドストラテジー（仮題 **LONGUE DURÉE**）。率いる体制 — バンド平等主義（「原始共産制」）、貢納制帝国、封建制、自由主義資本主義、中央計画… — によって、使える行動・見える情報・行動に消費する通貨・成功の物差しが変わり、**遊び方そのもの**が変わる。異なる経済体系の政体同士は、明示的な**交換プロトコル**（贈与、朝貢、交易港、市場、二国間清算）を通じて交易する。

長期的な設計は、ホモ・サピエンスの出現から異星文明との恒星間競争までを対象とする（[Docs/Design/Overview.ja.md](./Docs/Design/Overview.ja.md)）。現在のコードは**シンプルなプレイアブル・プロトタイプ**で、1840〜1991年・8政体・5体制レンズ・5プロトコルをターミナルUIで遊べる（[Docs/Architecture.ja.md](./Docs/Architecture.ja.md)）。

## セットアップ（初回）

必要なもの: [Rust](https://rustup.rs/)（stable、2024 edition）と、Unicode対応のターミナル（Windows Terminalで動作）。

```bash
git clone https://github.com/konbraphat51/HistSimGame.git
cd HistSimGame
cargo run --release -p histsim_tui
```

## 実行（2回目以降）

```bash
cargo run --release -p histsim_tui                 # 本体の試作（1840年シナリオ）
cargo run --release -p histsim_lab                 # 体験ラボ（設計の側面ごとの試作）
cargo run --release -p histsim_lab -- heritage 42  # ラボを直接、シード固定で開く
```

## 遊び方

開始画面で政体を選ぶ（上下キー、Enter）。ゲームは一時停止状態で始まる。

| キー            | 操作                                   |
| --------------- | -------------------------------------- |
| Space           | 一時停止／再開                         |
| `+` / `-`       | 速度 1〜5                              |
| `1`〜`5`        | タブ: 概要、行動、交換、世界、ログ     |
| `v`             | 地図の視点切替（世界／欧州／東アジア） |
| `[` / `]`       | 前／次の地域を選択                     |
| 上下, `j`/`k`   | 選択を移動                             |
| Enter           | 行動を実行／交換を提案                 |
| Tab / Shift-Tab | 交換フォームの項目を移動               |
| 左右, PgUp/PgDn | フォーム項目・数量を変更               |
| `x`             | 選択中の交換チャネルを閉じる           |
| `?`             | ヘルプ                                 |
| `q`             | 終了                                   |

同じシナリオを、イギリス（正確な市場の数値）、清（戸籍に縛られた数値、交易港）、ゾミア高地民（数値ではなく言葉、戦場の霧）で遊び比べ、革命を起こして中央計画（信頼区間付きの水増しされた計画報告）を体験してみてほしい。

## 主要コマンド

```bash
cargo test                                          # 全テスト（コア＋TUI＋ラボの描画テスト）
cargo run --release -p histsim_lab -- [lab] [seed]  # 体験ラボ（lab: heritage, divergence, knowledge, culture, allocation, legal, warfare, colony, firm, gateway, encounter, regimes）
cargo run -p histsim_core --example headless_run    # AIのみで150年走らせ10年ごとに要約
cargo fmt && cargo clippy                           # Rustの整形とリント
pnpm dlx prettier@3 --write "**/*.md"               # Markdownの整形
```

## ドキュメント

- 設計: [Docs/Design/](./Docs/Design/)。まず [Overview.ja.md](./Docs/Design/Overview.ja.md) を読む。その §12 に全28本の設計書（体制、交換、経済、地図、地理、言語と文化遺産、文化、技術、法、戦争、AI、時代、宇宙、UI、イベント、進行、表現、マルチプレイ、評価、参考文献）の一覧がある
- 体験ラボ: [Docs/Labs/README.ja.md](./Docs/Labs/README.ja.md)。設計の12側面（言語と継承、地理と分岐、技術、文化と宗教、経済、法と統治能力、戦争と交渉、宇宙植民地、ホスト体制の下の企業、ゲートウェイとしての企業、体制の出会い、新しい4体制）をそれぞれ約5分で体験できる試作と、その遊び方ガイド
- コード構成: [Docs/Architecture.ja.md](./Docs/Architecture.ja.md)
