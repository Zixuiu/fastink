# 本地回放和基线更新

从 `rust` 目录运行 `cargo run --locked --release -- record`。需要明确引擎时，运行以下命令。

```sh
cargo run --locked --release -- --engine camoufox \
  --camoufox-executable /path/to/camoufox record
```

回放逐个比较 Rust 和原 Python 渲染路径。普通样本比较状态码、完整快照及所有引用。拒绝访问、挑战页和限流用例校验 422。JSON 报告包含样本名、状态码、不同字段和结果摘要。匹配失败时退出码为非零；报告仅存摘要，可重定向到本地文件。

更新已批准的静态样本时，在父目录用 `python3 mvp.py --capture` 重新生成 Chromium 基线。Camoufox 则运行 `python3 mvp.py --engine camoufox --camoufox-executable /path/to/camoufox --capture`。原型的样本内容变化后，也要同步 `rust/fixtures.json`。检查变更，再重新编译并跑两种引擎的回放。常规回放只比较输出，基线更新由 `--capture` 显式触发。
