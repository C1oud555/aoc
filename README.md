# Advent of Code (Rust)

一文件一天：`src/y<year>/d<day>.rs` 里写 `part1` / `part2`，结尾一个 `aoc::day!` 同时完成注册、示例和断言。没有中央列表，没有 `build.rs`，没有 `match day { ... }`。

```rust
// src/y2015/d01.rs
pub fn part1(input: &str) -> String { /* ... */ "-1".to_string() }
pub fn part2(input: &str) -> String { /* ... */ "5".to_string() }

aoc::day! {
    example: "()())",
    part1 => -1,
    part2 => 5,
}
```

## 快速开始

```sh
cargo aoc list          # 已实现的天
cargo aoc 2015 1 -e     # 跑示例
cargo aoc all -e        # 全部示例
cargo test              # 所有天的示例断言
```

输入需要自己从题目页下载，放到 `input/<year>/<dd>.txt`（已 git 忽略）：

```sh
cargo aoc 2024 1        # 读 input/2024/01.txt
```

## 加一天

```sh
cargo aoc new 2024 5
```

它会创建 `src/y2024/d05.rs`，并把 `pub mod d05;` / `pub mod y2024;` 按序插进对应文件。然后：

1. 把题目示例粘进 `example:`（多行用 `indoc::indoc!`）；
2. 实现 `part1` / `part2`；
3. 把示例答案填进 `part1 => ...` / `part2 => ...`；
4. 下载输入到 `input/2024/05.txt`；
5. `cargo aoc 2024 5 -e` 对答案，`cargo aoc 2024 5` 拿真实结果，`cargo solve 2024 5` 看 release 耗时。

## 命令

| 命令 | 作用 |
| --- | --- |
| `aoc` | 跑「今天」的题（按 EST 日历，12 月 1–25 日） |
| `aoc <year>` | 该年全部已实现的天 |
| `aoc <year> <day>...` | 指定天 |
| `aoc <day>...` | 跨年份跑这个 day |
| `aoc all` | 全部，默认按 CPU 数并行 |
| `aoc list` | 清单：哪些天有 part1/part2/example/输入 |
| `aoc bench [year] [day]` | 计时（min/mean），`-n` 指定次数 |
| `aoc new <year> <day>` | 生成模板并登记模块 |
| `aoc help` | 用法 |

flag：`-e/--example` 用示例输入，`-j/--jobs <n>` 并行度，`-n/--iters <n>` bench 次数。

`cargo aoc` 和 `cargo solve` 是 `.cargo/config.toml` 里的别名，分别等于
`cargo run --quiet -- ...` 和 `cargo run --release --quiet -- ...`。
`--` 不能省：否则 `-j`、`-n` 这类参数会被 cargo 自己吃掉（`cargo run -j 4 2024 5` 里程序只收到 `2024 5`）。

## 约定

- 签名固定为 `pub fn part1(input: &str) -> String`（`part2` 同理），返回 `String` 是因为 AoC 答案有数字也有字母。
- **year/day 不写在代码里**：注册时记录 `module_path!()`，`src/y2024/d05.rs` → `(2024, 5)`。文件和目录就是唯一真相，复制文件不会串号；直接把一天放进错误年份目录会立刻报错。
- `example:` 必填，它是 `-e` 的输入，也是生成测试的输入。
- `part2` 不想写就不写，运行时会显示 `(not registered)`。
- 期望答案写 `""` 表示「先注册、暂不断言」——`aoc new` 生成的骨架就是这样，所以脚手架不会让 `cargo test` 变红。
- 额外的小测试直接写 `#[cfg(test)] mod tests`，和宏生成的 `example_part1/2` 共存。

## 测试

- `cargo test` — 每天两个示例测试，由 `aoc::day!` 生成，**不需要任何输入文件**，所以新 clone / CI 都能跑。
- `cargo test y2024::d05` — 只跑某一天。
- `cargo test -- --ignored` — 用 `input/` 下的真实输入把所有天跑一遍，只断言不 panic。这是重构 `util` 里的 `Grid`/`parse` 时的回归网。

## 设计取舍

- **linkme 而不是 inventory**：注册表就是 `&'static [DaySpec]`，没有启动期构造函数、没有运行时代价；代价是引入过程宏依赖。两者都不保证顺序，所以启动时统一按 `(year, day)` 排序。
- **不用 `build.rs`**：自动发现目录确实能再省一行 `mod`，但要生成模块并做符号探测，IDE 和报错都会变间接。手写 `mod` 行 + `aoc new` 自动维护足够省事。
- **不用 clap**：只需要 6 个参数，手写解析约 80 行，省掉每次 `cargo build` 的几秒。
- **不下载输入**：个人数据，手动放到 `input/`，仓库里不留 cookie，也不替用户发请求。
- `[profile.dev] opt-level = 1`：解法常有 O(n²) 搜索，debug 下慢到没法调试。

## 依赖

- `linkme` — 链接期注册
- `indoc` — 可读的多行示例

`util/` 里自带 `Grid`、`Point`、`Dir`、`ints`、`blocks` 等常用工具，需要更多时再按需加 crate。
