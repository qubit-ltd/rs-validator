# rs-validator 原子操作迁移实施计划

> 面向主控 agent。按调度图使用 `subagent-driven-development` 派发独立任务，以复选框跟踪进度。

**目标**　使用同级 `rs-atomic` 0.19 源码迁移五个文件中的原子操作，保持编号、计数和内存序语义。

**设计依据**　[迁移设计](rs-atomic-0.19-migration-design.zh_CN.md)和上游 [0.19 设计](../../rs-atomic/doc/atomic_design.v0.19.zh_CN.md)第 5、6.1、11.1 节。

## 主控准备与交接

- [ ] 从 `rs-validator` 仓库根目录执行 `git status --short`、`git diff -- Cargo.toml Cargo.lock src/report/failure_id.rs README.md README.zh_CN.md` 与 `git -C ../rs-atomic rev-parse HEAD`。核对工作树已有的 `0.2.0`、Rust `1.100.1`、std `try_update` 和 README 版本调整。用包含这些变更的已审阅基线派工，保护用户现有变更。若尚未提交，可在隔离副本中建立该基线，最终只应用迁移增量。
- [ ] 为每个独立任务提供从 T1 同一基线创建的工作树。若工作树位于其他目录，给它准备同级 `rs-atomic` 检出或指向已核对的源码的链接。每个 agent 首先核对 `../rs-atomic/Cargo.toml` 的 `0.19.0` 及上游 HEAD；同批任务使用同一个上游版本。不要把绝对路径写入 manifest。
- [ ] 每次派工附本任务的文件、代码替换规则、基线 SHA、验收命令和写入集合。各工作树使用独立的绝对 `CARGO_TARGET_DIR`，避免争用构建目录。按工作树导出 `RUSTUP_TOOLCHAIN=1.100.1`，让文档测试在临时目录中启动的子 Cargo 也使用同一工具链。
- [ ] 收取每个 agent 的变更提交或补丁、验证命令及结果、逐调用点的类型和内存序核对、仍需处理的差异。共享 manifest 和锁文件由主控持有。若需要跨写入集合修正，先由主控审查并重新分配文件所有权。

## 调度图

| 任务 | 前置任务 | 解锁产物 | 写入集合 | 本地验证 | 集成验证 | 审查时机 |
| --- | --- | --- | --- | --- | --- | --- |
| T1 路径依赖 | 无 | 同一基线上的 manifest 与锁文件，`cargo check` 通过 | `Cargo.toml`、`Cargo.lock` | `cargo check --locked --all-features` | T5 | 立即 |
| T2 报告 ID | T1 | 检查式分配与唯一性用例 | `src/report/failure_id.rs`、`tests/report/validation_report_tests.rs` | `cargo test --locked --test report_tests` | T5 | 即时核对生产内存序 |
| T3 绑定计数 | T1 | 两个绑定测试文件的等价计数 | `tests/binding/bound_validator_tests.rs`、`tests/binding/contextual_adapter_tests.rs` | 两个 `binding_tests` 过滤命令 | T5 | 批量 |
| T4 注册与文档计数 | T1 | 两个独立测试目标的计数及版本 fixture | `tests/inventory_error_tests.rs`、`tests/documentation_examples_tests.rs` | inventory 测试与示例提取测试 | T5 | 批量 |
| T5 合并与验收 | T2、T3、T4 | 整合后的迁移增量与验收记录 | 主控集成工作树；溢出探针仅在临时包中 | 源码、补丁与依赖解析审查 | 默认和全 feature 测试 | 立即 |

## 任务拓扑依赖图

```mermaid
flowchart TD
    T1["T1 路径依赖"] --> T2["T2 报告 ID"]
    T1 --> T3["T3 绑定计数"]
    T1 --> T4["T4 注册与文档计数"]
    T2 --> T5["T5 合并与验收"]
    T3 --> T5
    T4 --> T5
```

T1 审查通过后，同时派发 T2、T3、T4。T5 单独运行全量测试，依次执行两种配置。

## T1 路径依赖

- [ ] 在 `Cargo.toml` 现有 `[dependencies]` 添加以下条目。

```toml
qubit-atomic = { version = "0.19", path = "../rs-atomic" }
```

- [ ] 运行 `cargo check --all-features` 解析依赖和更新锁文件，再运行 `cargo check --locked --all-features`。用 `cargo tree --locked -p qubit-validator --all-features` 确认 `qubit-atomic v0.19.0` 来自预期路径，并核对锁文件中直属依赖及其 `arc-swap`、`portable-atomic` 等解析结果。审查锁文件差异，避免顺带更新无关依赖。
- [ ] 向三个执行 agent 提供审查通过的 T1 提交。之后发现锁文件问题时由主控在 T1 或集成基线上修正。

## T2 报告 ID

- [ ] 修改 `src/report/failure_id.rs`，使用以下导入和实现，保留现有函数文档、`#[must_use]` 和 `FailureId` 定义。

```rust
use qubit_atomic::atomic::primitive::AtomicU64;

#[must_use]
pub(crate) fn next_report_id() -> u64 {
    static NEXT_REPORT_ID: AtomicU64 = AtomicU64::const_new(1);
    NEXT_REPORT_ID
        .relaxed()
        .try_fetch_inc()
        .expect("validation report identity space exhausted")
}
```

- [ ] 在 `tests/report/validation_report_tests.rs` 增加以下用例，复用已有 `record_failure`。并发用例保护唯一性，耗尽与取旧值由 T5 的独立探针检查。

```rust
#[test]
fn test_parallel_reports_issue_distinct_failure_ids() {
    use std::collections::HashSet;
    use std::sync::Barrier;
    use std::thread;

    const THREADS: usize = 8;
    const REPORTS_PER_THREAD: usize = 64;
    let start = Barrier::new(THREADS);
    let ids = thread::scope(|scope| {
        let threads: Vec<_> = (0..THREADS)
            .map(|_| {
                scope.spawn(|| {
                    start.wait();
                    (0..REPORTS_PER_THREAD)
                        .map(|_| record_failure(&mut ValidationReport::new(), 0))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        threads
            .into_iter()
            .flat_map(|thread| thread.join().expect("report worker"))
            .collect::<HashSet<_>>()
    });
    assert_eq!(ids.len(), THREADS * REPORTS_PER_THREAD);
}
```

- [ ] 执行 `cargo test --locked --test report_tests`。并发用例与原有跨报告归属、跳过、限额行为全部通过。提交此任务的两个文件并回传结果。

## T3 绑定计数

- [ ] 在 `tests/binding/bound_validator_tests.rs` 使用 `use qubit_atomic::Atomic;` 替换标准库原子导入。按表更新，并保留原有构造位置、`Arc` 和断言值。

| 位置 | 替换后的代码 |
| --- | --- |
| `CountingPrepared` 定义 | `struct CountingPrepared(Atomic<usize>);` |
| `CountingPrepared::validate` | `self.0.relaxed().fetch_add(1);` |
| 两处 `CountingPrepared` 构造 | `Arc::new(CountingPrepared(Atomic::<usize>::new(0)))` |
| 两处 `prepared.0` 读取 | `prepared.0.load_relaxed()` |
| `CountingAdapter::calls` 类型 | `calls: Arc<Atomic<usize>>,` |
| `CountingAdapter::validate` | `self.calls.seq_cst().fetch_add(1);` |
| clone 测试中的 `calls` 构造和读 | `let calls = Arc::new(Atomic::<usize>::new(0));`、`assert_eq!(calls.load_seq_cst(), 2);` |

- [ ] 在 `tests/binding/contextual_adapter_tests.rs` 使用 `use qubit_atomic::Atomic;`。在 `test_typed_context_closure_rejects_wrong_target_type_before_invocation` 写为 `let calls = Arc::new(Atomic::<usize>::new(0));`，闭包内使用 `calls.seq_cst().fetch_add(1);`，两处读取分别写为 `assert_eq!(calls.load_seq_cst(), 0);` 和 `assert_eq!(calls.load_seq_cst(), 1);`。显式写出 `usize`，供有序视图选择整数特化。
- [ ] 执行 `cargo test --locked --test binding_tests bound_validator_tests` 和 `cargo test --locked --test binding_tests contextual_adapter_tests`。确认两个过滤器均运行了测试，且全部通过。提交两个测试文件。

## T4 注册与文档计数

- [ ] 在 `tests/inventory_error_tests.rs` 以 `use qubit_atomic::atomic::primitive::AtomicUsize;` 替换标准库原子导入。声明 `static DESCRIPTOR_CALLS: AtomicUsize = AtomicUsize::const_new(0);`，在 `counted_descriptor` 中改为 `DESCRIPTOR_CALLS.relaxed().fetch_add(1);`，三处断言的读均改为 `DESCRIPTOR_CALLS.load_relaxed()`。
- [ ] 在 `tests/documentation_examples_tests.rs` 以 `use qubit_atomic::atomic::primitive::AtomicU64;` 替换标准库原子导入。在 `TemporaryApp::new` 中声明 `static NEXT_ID: AtomicU64 = AtomicU64::const_new(0);`，用 `NEXT_ID.relaxed().fetch_add(1)` 作为原格式化参数。
- [ ] 同一文件内将 `INSTALLATION`、`VALID_README` 的安装版本改为 `0.2`，错误文案和两处相关断言同步改为 `0.2`。错误版本测试从合法的 `0.2` 替换成 `0.1`；额外依赖测试从合法的 `0.2` 替换成 `0.2` 加上 `other = "1"`。保留临时应用的自身版本 `0.1.0` 和已有相对依赖解析逻辑。

```rust
const INSTALLATION: &str = "[dependencies]\nqubit-validator = \"0.2\"";
// 错误版本用例
let readme = VALID_README.replace("qubit-validator = \"0.2\"", "qubit-validator = \"0.1\"");
// 额外依赖用例
let readme = VALID_README.replace("qubit-validator = \"0.2\"", "qubit-validator = \"0.2\"\nother = \"1\"");
```

- [ ] 执行 `cargo test --locked --features inventory --test inventory_error_tests` 和 `cargo test --locked --test documentation_examples_tests test_extract_`。预期缓存用例和所有提取用例通过。示例的嵌套 Cargo 构建归 T5。提交两个测试文件。

## T5 合并与验收

- [ ] 按 T2、T3、T4 的顺序整合已审查增量。执行 `git diff --check <迁移前基线SHA>`。审查基线以来的 diff，确认写入集合、显式内存序、整数宽度以及 panic 文案。执行下列扫描并复核全部匹配。第一条预期零匹配，第二条预期只匹配两个绑定计数文件及另三个迁移文件中的原子入口。

```bash
rg -n 'std::sync::atomic|core::sync::atomic|Ordering::|as_std_atomic' src tests examples
rg -n 'qubit_atomic|\.relaxed\(\)|\.seq_cst\(\)|load_(relaxed|seq_cst)' src tests examples
```

- [ ] 执行 `cargo fetch --locked` 准备离线依赖。
- [ ] 用临时 Cargo 包验证溢出边界。从集成工作树的根目录执行，探针与生产代码使用同一个 checked 操作。预期所有断言通过。

```bash
atomic_source="$(cd ../rs-atomic && pwd -P)"
probe_dir="$(mktemp -d)"
mkdir "$probe_dir/src"
cat > "$probe_dir/Cargo.toml" <<EOF_MANIFEST
[package]
name = "report-id-overflow-probe"
version = "0.0.0"
edition = "2024"
[dependencies]
qubit-atomic = { version = "0.19", path = "$atomic_source" }
EOF_MANIFEST
cat > "$probe_dir/src/main.rs" <<'EOF_RUST'
use qubit_atomic::atomic::primitive::AtomicU64;

fn main() {
    let next = AtomicU64::const_new(u64::MAX - 1);
    assert_eq!(next.relaxed().try_fetch_inc(), Ok(u64::MAX - 1));
    assert_eq!(next.relaxed().try_fetch_inc(), Err(u64::MAX));
    assert_eq!(next.relaxed().try_fetch_inc(), Err(u64::MAX));
    assert_eq!(next.load_relaxed(), u64::MAX);
}
EOF_RUST
cargo run --offline --manifest-path "$probe_dir/Cargo.toml"
```

- [ ] 按顺序执行 `cargo test --locked --offline` 和 `cargo test --locked --offline --all-features`。验收库存注册应出现在第二轮；两轮的文档测试应均通过，包括中英文 README 和用户指南创建的临时路径依赖应用。若离线探针或子 Cargo 报缺包，先检查 T1 的依赖解析与缓存准备情况。
- [ ] 检查现有 CI 是否提供同级上游源码。若单仓库 CI 无该布局，在交接中列出缺失的检出条件。发布验收单独确认 registry 可用性与打包构建。记录所用上游提交、验证命令和结果、标准库原子调用剩余清单。若清单非空，每处写明路径、当前类型、阻塞迁移的契约和保留理由。
