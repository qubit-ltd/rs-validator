# rs-validator 原子操作迁移设计

## 范围与依赖

将报告 ID 分配器和测试中的计数器迁移到同级源码仓库 `../rs-atomic`。审查依据为当前 `rs-validator` 工作树以及 `rs-atomic` 的 `2cc8150f019ba8827ece1d88327a8aa46af84f12`，其包名为 `qubit-atomic`，版本为 `0.19.0`。两个项目当前均声明 Rust `1.100.1`。下游当前没有 `qubit-atomic` 直接依赖，已发现的调用全部来自标准库。

在 `Cargo.toml` 的 `[dependencies]` 添加 `qubit-atomic = { version = "0.19", path = "../rs-atomic" }`，并通过 Cargo 更新已跟踪的 `Cargo.lock`。本地构建使用相对路径，版本约束限制所引用源码的兼容范围。运行时代码和测试共享该依赖。保留现有默认 feature 和可选 `inventory` feature。

单仓库检出要构建这份迁移分支，需要在预期的相对位置提供上游源码。现有 CI 使用共享 workflow，落地前需确认检出布局。Cargo 打包会使用版本依赖，独立发布需确认 registry 中已有兼容的 `qubit-atomic`，并单独验证打包后的构建。

## 内存序与返回值

以 [0.19 设计第 5、6.1 和 11.1 节](../../rs-atomic/doc/atomic_design.v0.19.zh_CN.md) 和 [实现](../../rs-atomic/src/atomic/atomic/integer_ops.rs) 为准。上游早期的 [设计备忘](../../rs-atomic/doc/atomic_design.v0.19-design-notes.zh_CN.md) 记录了整数加减曾采用 Relaxed，0.19 将 `fetch_inc`、`fetch_dec`、`fetch_add` 和 `fetch_sub` 的默认内存序改为 AcqRel。0.19 默认读为 Acquire，写为 Release，更新循环成功为 AcqRel、初读和失败为 Acquire。

| 原操作 | 0.19 等价入口 | 保留的语义 |
| --- | --- | --- |
| 静态标量 `AtomicU64::new(n)` 或 `AtomicUsize::new(n)` | `qubit_atomic::atomic::primitive` 下的同名别名，调用 `const_new(n)` | 初值与静态生命周期 |
| 运行期创建 `AtomicUsize` | `qubit_atomic::Atomic<usize>`，调用 `Atomic::<usize>::new(n)` | 同宽度、同初值，沿用现有 `Arc` 共享方式 |
| `try_update(Relaxed, Relaxed, \|x\| x.checked_add(1))` | `relaxed().try_fetch_inc()` | 初读、成功和失败均为 Relaxed；成功返回旧值，溢出拒绝写入 |
| `fetch_add(1, Relaxed)` | `relaxed().fetch_add(1)` | Relaxed 环绕加一，返回旧值 |
| `fetch_add(1, SeqCst)` | `seq_cst().fetch_add(1)` | SeqCst 环绕加一，返回旧值 |
| `load(Relaxed)` / `load(SeqCst)` | `load_relaxed()` / `load_seq_cst()` | 对应的读内存序 |

## 逐文件设计

| 文件 | 原子位置 | 迁移后的行为 |
| --- | --- | --- |
| `src/report/failure_id.rs` | `next_report_id` 的 `NEXT_REPORT_ID` | 一个进程内的同一静态 `u64`，初值 1。一次成功的检查式 RMW 领取旧值。最后可领取 `u64::MAX - 1`，随后保留 `u64::MAX` 并按原文案 panic。 |
| `tests/inventory_error_tests.rs` | `DESCRIPTOR_CALLS` | 保留一次 Relaxed 自增、三处 Relaxed 读取和 `inventory` feature 门控；继续验证重复注册错误被缓存。 |
| `tests/documentation_examples_tests.rs` | `TemporaryApp::new` 的 `NEXT_ID` | 静态 `u64` 初值 0，保留 Relaxed 自增返回的旧值，目录名依旧由文档名、进程 ID、时间戳和流水号组成。 |
| `tests/binding/bound_validator_tests.rs` | `CountingPrepared`、`CountingAdapter::calls` | 前者保留 Relaxed 自增和读；后者保留 SeqCst 自增和读、现有 `Arc` 共享以及 clone 后共用 prepared 实例的断言。 |
| `tests/binding/contextual_adapter_tests.rs` | `test_typed_context_closure_rejects_wrong_target_type_before_invocation` 的 `calls` | 保留 SeqCst 自增和两次 SeqCst 读取，继续验证目标类型错误时闭包调用次数为零。 |

报告 ID 只区分归属，唯一性来自同一个原子位置上的读改写。报告内容的共享方式由调用者决定，编号无发布职责。测试计数器保留已有顺序，即使当前断言只涉及计数值。报告 ID 需要定宽、溢出拒绝并返回旧值，直接使用标量的 checked 操作。文档与测试计数保持原有环绕语义。

当前没有需要保留的 std 原子调用，也无需通过后端访问器回退。范围包括源码、测试、示例和产品文档中的直接原子操作。`Arc`、注册表的一次性初始化与依赖内部的原子操作继续由各自的接口管理。保持 `FailureId`、`ValidationReport`、绑定接口及测试案例的可观察行为。

## 验收

- 静态审查五个文件的初值、位宽、内存序和取新旧值方向，确认没有标准库原子类型或显式 `Ordering` 的残留。
- 针对报告 ID 保留跨报告拒绝测试，补充并行创建报告时首个失败 ID 的唯一性检查。用独立计数器探针验证 `MAX - 1 → MAX`、第一次返回 `MAX - 1`、之后持续拒绝且值保持为 `MAX`。
- 分别执行默认配置和全 feature 测试。文档集成测试创建的临时应用会使用离线路径构建，需要先准备锁定的传递依赖。
- 当前两份 README 的安装示例已写成 `0.2`，示例提取测试仍要求 `0.1`。基线已复现该失败。迁移同一测试文件时同步更新校验和 fixture，并保留错误版本及额外依赖的拒绝测试。
