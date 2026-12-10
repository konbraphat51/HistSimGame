# 体験ラボ

> 英語版（正）: [README.md](./README.md)。コードの構成: [../Architecture.ja.md](../Architecture.ja.md)

各ラボは、設計の1側面を遊べる小さなターミナル試作である。設計書が約束する「体験」を約5分で確かめられ、あらゆる結果の原因が見える。ラボはバランス調整済みのゲーム内容ではない。定数は例示的であり、各ガイドに単純化の一覧と、試遊で答えるべき未解決の問いを載せている。

```bash
cargo run --release -p histsim_lab               # 全ラボのメニュー
cargo run --release -p histsim_lab -- heritage   # ラボを直接開く
cargo run --release -p histsim_lab -- legal 42   # シードを固定して開く（再現可能）
```

ランチャーのキー: メニューでは `1`〜`9` と `a`〜`c` でラボを直接開く（下表の `#` 列）。Esc でメニューへ戻る、F1 でそのラボの全キー、F2 で英語/日本語の切替。

| #   | ラボID       | ラボ                     | 確かめる体験                                                                                | ガイド                                 | 設計書                                                                                                                       |
| --- | ------------ | ------------------------ | ------------------------------------------------------------------------------------------- | -------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| 1   | `heritage`   | 言語と継承               | スラヴ風の言語がトウモロコシの土地に着くと、料理とその名が自らの語から生まれ、語源を辿れる  | [Heritage.ja.md](./Heritage.ja.md)     | [LanguageAndHeritage.ja.md](../Design/LanguageAndHeritage.ja.md)                                                             |
| 2   | `divergence` | 地理と分岐               | どの大陸が先行するかはシードで変わり、砂漠は薄いまま。「なぜここか」が見える                | [Divergence.ja.md](./Divergence.ja.md) | [GeographyAndDivergence.ja.md](../Design/GeographyAndDivergence.ja.md)                                                       |
| 3   | `knowledge`  | 技術                     | 発見はハザード、接触に沿った拡散、孤立による喪失、知識の霧                                  | [Knowledge.ja.md](./Knowledge.ja.md)   | [Technology.ja.md](../Design/Technology.ja.md)                                                                               |
| 4   | `culture`    | 文化と宗教               | 分布としての文化、接触による浸透、宣伝の信用負債と選好偽装のカスケード                      | [Culture.ja.md](./Culture.ja.md)       | [CultureAndReligion.ja.md](../Design/CultureAndReligion.ja.md)                                                               |
| 5   | `allocation` | 経済                     | 互酬・再分配・市場のソルバー、偏った計画報告、行列、二重価格の裁定                          | [Allocation.ja.md](./Allocation.ja.md) | [Economy.ja.md](../Design/Economy.ja.md)                                                                                     |
| 6   | `legal`      | 法と統治能力             | 体制固有の立法手続と5つのストックの消費、デ・ジュリ対デ・ファクトと緊張                     | [Legal.ja.md](./Legal.ja.md)           | [LegalCode.ja.md](../Design/LegalCode.ja.md)、[RegimeSystem.ja.md](../Design/RegimeSystem.ja.md)                             |
| 7   | `warfare`    | 戦争と交渉               | 凝集力と追撃が勝敗を決める、補給圏、意図による命令と遅延、フィアロンの交渉モデル            | [Warfare.ja.md](./Warfare.ja.md)       | [WarAndDiplomacy.ja.md](../Design/WarAndDiplomacy.ja.md)                                                                     |
| 8   | `colony`     | 宇宙植民地               | 光速遅延下の憲章統治、古い情報、遅れて届く命令、自治への漂流、輸送中の利子                  | [Colony.ja.md](./Colony.ja.md)         | [SpaceAndXenology.ja.md](../Design/SpaceAndXenology.ja.md)                                                                   |
| 9   | `firm`       | ホスト体制の下の企業     | 同じ工場が5つのホスト体制で5つの別のゲームになる。家は法人より長く続く                      | [Firm.ja.md](./Firm.ja.md)             | [PlayableFirms.ja.md](../Design/PlayableFirms.ja.md)                                                                         |
| a   | `gateway`    | ゲートウェイとしての企業 | 財の価値を異なる尺度で測る2つの体制の間に立つ商社。各側は取引を自分の言葉で見る             | [Gateway.ja.md](./Gateway.ja.md)       | [PlayableFirms.ja.md](../Design/PlayableFirms.ja.md)、[StagesAndSystems.ja.md](../Design/StagesAndSystems.ja.md)             |
| b   | `encounter`  | 体制の出会い             | 任意の2体制について、評価クラス、機能するプロトコル、それを広げるゲートウェイ、典型的な失敗 | [Encounter.ja.md](./Encounter.ja.md)   | [StagesAndSystems.ja.md](../Design/StagesAndSystems.ja.md)、[InterRegimeExchange.ja.md](../Design/InterRegimeExchange.ja.md) |
| c   | `regimes`    | 新しい4体制              | 分節社会、軍閥領、パトロン型体制、コミューン連邦を、それぞれ1つのジレンマを軸に遊ぶ         | [Regimes.ja.md](./Regimes.ja.md)       | [StagesAndSystems.ja.md](../Design/StagesAndSystems.ja.md)                                                                   |

## フィードバックの返し方

各ガイドの末尾に未解決の問いがある。最も役立つ試遊フィードバックはそれに答えるものである。体験は現実的だったか（リアリティ）、状況の内側にいると感じたか（没入）、なぜそうなったか辿れたか（納得性）、そして最後に、楽しかったか。
