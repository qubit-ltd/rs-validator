# qubit-validator 设计

[English](design.md)

适用版本：`qubit-validator` 0.2.x · 最低 Rust 版本：1.100.1

## 目标与非目标

本 crate 有四个目标：

- 让验证规则保持类型安全并可直接调用；
- 通过小型、安全的类型擦除边界支持配置化执行；
- 使注册过程确定且可诊断；
- 将违规项、跳过、绑定失败和执行错误表示为不同的公共概念，同时避免在报告和普通错误格式化中自动暴露被拒绝的输入。

本 crate 不发现对象属性、不遍历对象图、不编译模型路径、不调度验证器集合、不本地化消息，也不规定应用应如何存储声明。这些策略均位于本 crate 之外。

## 四层边界

1. **类型化声明。** `Validator<T, C>` 是面向领域的契约。直接调用方仍可看到具体的输入类型、上下文类型和错误类型。
2. **准备与绑定。** `PreparedValidator` 是类型擦除后的执行边界。`ValidatorSignature` 声明接受的 `InputType`、有序依赖槽位和准备函数。`ValidatorDescriptor` 选择一个签名并生成 `BoundValidator`。
3. **注册与查找。** `ValidatorRegistration` 把稳定的 `ValidatorId` 和静态描述符与 `RegistrationSource` 配对。`ValidatorRegistry` 冻结注册、诊断冲突，并支持查找和绑定。
4. **执行与报告。** `BoundValidator` 使用 `BoundValidationContext` 验证借用的 `ValidationValue`，返回 `ValidationOutcome` 或 `ExecutionError`。调用方将最终违规项与跳过记录汇总到 `ValidationReport`。

各层通过公共契约向内依赖。尤其是，注册表不会检查验证器的实现类型，报告也不会驱动执行。

## 从声明到报告的数据流

```mermaid
flowchart LR
    V["Validator<T, C>"] --> P[预备验证器]
    S[验证器签名] --> D[验证器描述符]
    S -- PrepareFn --> P
    D --> R[验证器注册]
    R --> G[验证器注册表]
    G --> B[已绑定验证器]
    P --> B
    B --> O[验证结果]
    B --> E[执行错误]
    O --> Q[验证报告]
```

描述符绑定会创建 `ArgumentReader`，并在调用所选签名的准备函数之前拒绝重复参数名。工厂读取它认识的参数并返回拥有所有权的预备实例；准备成功后，绑定层检查是否仍有未消费参数。必需参数与取值约束仍由工厂负责。绑定过程选择一个签名，并直接在已绑定验证器中存储所选输入类型、签名依赖槽位、预备实例和规则 ID。模型元数据负责校验实际依赖声明。`BoundValidator::try_from_prepared<T>` 会在预备实例的输入类型不是 `T` 或声明了依赖时返回绑定错误。每个预备实例都报告自身输入与依赖形状；绑定时会与静态签名比较，错配错误会附带规则 ID。执行过程先检查类型擦除后的输入和依赖值，再委托给预备实例。随后，已绑定验证器附加自己的规则 ID，把违规项草稿转换为最终违规项。

描述符绑定会在定义、签名选择、参数、准备或预备形状校验失败时附加请求的规则 ID，
同时保留错误类别及安全的参数或依赖元数据。注册表查找到规则后发生绑定错误时，
错误附带该注册项的规则 ID；若查找失败并返回 `MissingRule`，则尚未解析出规则 ID，
`BindError::rule_id()` 返回 `None`。需要报告请求文本的调用方应自行保留传给 `bind` 的 ID。

`prepare_contextual_*_validator` 适用于每个领域错误只映射为一条违规的规则。
`prepare_text_domain_rule` 和 `prepare_typed_domain_rule` 接收类型化领域规则、
依赖调用闭包及错误映射器。闭包把基础设施故障作为 `ExecutionError` 返回，
把领域错误放在单独的结果中。映射器会将每个领域错误转换为一条及多条安全的
违规草稿，不能将失败的领域结果判为有效。闭包可在领域结果旁返回本次调用的元数据，供错误映射使用；
空违规草稿列表会被视为适配器契约错误。若闭包已经构造好 `PreparedOutcome`，
仍可使用较底层的 `prepare_text_with_context` 或 `prepare_typed_with_context`。
通过 `BoundValidator` 执行时会进行输入、依赖检查并绑定规则 ID。直接调用预备验证器的调用方须自行提供符合其声明契约的上下文。

`ValidationReport` 位于执行的下游：调用方决定 occurrence 顺序、报告限制和是否继续。成功的 `record_outcome` 调用必须使用非递减 occurrence；同一位置可以记录多次。传入较小位置会返回 `ValidationOutcomeError::OutOfOrderOccurrence`，且不修改报告。结果按调用顺序追加，不做排序，以保持已签发 `FailureId` 的索引稳定。`record_outcome` 返回 `RecordedOutcome`，包含完整性状态和本次保留的原始失败 ID。先决条件失败的跳过项使用同一报告签发的不透明 `FailureId` 引用先前失败。报告在修改前校验归属、存在性和唯一性。引用不占用违规项限额；即使该限额已满，先决条件跳过项也必须引用至少一条此前保留的失败。`failure_count()` 与 `failures()` 只统计原始违规项，`failure(id)` 可解析引用。跳过限额只作用于跳过 occurrence。

报告会为每条已保留的原始失败保存传给 `record_outcome` 的 occurrence；同一 outcome 中保留的多条违规项共享该 occurrence。被违规限额拒绝的失败没有 `FailureId`，也不会保存 occurrence 条目。`failure_occurrence(id)` 可查询属于本报告且仍被保留的失败 occurrence，`failures_with_occurrences()` 按报告顺序迭代已保留失败及其 occurrence。`Violation` 本身不携带 occurrence。跳过项自身的位置仍通过 `SkippedValidation::occurrence()` 表示；跳过项引用的先决失败 ID 也可用于查询该失败的 occurrence。

`ValidationLimits` 只限制最终保留的违规项和跳过记录数量，不限制输入大小、验证工作量、依赖路径大小、一次提交的先决条件引用数量或构造 outcome 时已使用的内存。应用应在输入与执行边界管理这些资源限额。

## 描述符、签名和槽位不变量

- 描述符必须至少包含一个签名。
- 描述符不能包含两个输入形状相同的签名，因为输入形状是选择键。
- 输入形状是签名的唯一选择键；同一输入类型不能对应不同依赖规格。
- 签名内的每个依赖名称都必须非空且唯一。
- 签名的依赖规格由绑定器直接写入已绑定验证器；调用方不再重复回传。模型元数据仍核验实际依赖路径、类型和可选性。
- 运行时 `BoundValidationContext` 必须按相同顺序为每个槽位提供且只提供一个值。必需槽位不能包含 `ValidationValue::Missing`。
- 提供路径时，路径切片和值切片的长度必须相等。

依赖顺序是一项类似 ABI 的契约。虽然诊断信息中会显示名称，但执行过程按数值槽位读取依赖。因此，即使名称不变，重排槽位也是声明、绑定调用方和验证器实现之间需要协调的破坏性变更。

`ValidatorDescriptor::try_new` 会立即验证定义。`ValidatorDescriptor::new` 保持为 const 构造函数；注册表构造与绑定会在使用描述符之前对其进行验证。

## 参数的一次性消费

描述符绑定会创建 `ArgumentReader`，并在准备函数运行前拒绝重复名称。随后工厂读取它认识的参数。每个当前参数只能由一次类型化读取来消费。读取会先把参数标记为已消费，再进行解码，因此无法在出现类型或范围错误后改用其他读取器绕过错误。第二次读取会返回 `ParameterAlreadyConsumed`。

准备成功后，绑定层调用 `ArgumentReader::finish`。任何未消费的值都会报告为 `UnknownParameter`。必需参数与取值约束仍由工厂负责。拒绝重复项、一次性读取与绑定层的最终检查共同保证了参数处理的显式性和确定性。

## 错误分类

API 将预期的无效数据与配置或执行失败分开：

- 类型化验证器返回领域专用错误。适配器映射器把该错误转换为 `ViolationDraft`。
- `BindError` 表示配置无效：参数、签名选择、规则查找或依赖声明存在问题。
- `ValidatorRegistryError` 表示注册表冻结期间出现重复 ID 或无效描述符。
- `ValidationOutcome::Invalid` 携带最终 `Violation` 值，它是成功的执行结果，而不是 `ExecutionError`。
- `ValidationOutcome::Skipped` 使用 `SkipReason` 和不透明失败 ID 记录有意不执行的情况；失败 ID 必须属于同一报告中已保留的原始违规项。
- `ExecutionError` 表示类型擦除后的形状、依赖值、外部因素或适配器契约失败；可信调用方可显式访问其拥有型原因。
- `ValidationReport` 汇总违规项与跳过记录，并记录收集结果是否完整。配置限制拒绝记录，或调用方提前停止验证并调用 `mark_truncated()`，都会使 `is_truncated()` 返回 true；它本身不说明截断原因。`failure_count()` 等于已保留的原始违规项数量；跳过项只保存 ID。

  `Violation` 本身没有 occurrence；未写入报告的 `Violation` 也没有报告位置。对于已保留的失败，可用 `failure_occurrence(id)` 查询单条 occurrence，或用 `failures_with_occurrences()` 遍历 occurrence 与违规项。

下游 `rs-model-metadata` 集成会把 `ModelValidationError` 携带的报告标记为截断，因为执行没有完成。实际失败原因由外层错误提供；截断本身不能说明原因。部分报告只用于诊断，不能证明验证已通过。

不包含任何违规项草稿的无效预备结果属于适配器契约失败。跳过 variant 也有形状不变量：`MissingOptional` 不携带先决条件违规项，而 `FailedPrerequisite` 至少携带一个违规项。

## 路径与脱敏

`ValidationPath` 存储结构化的 `PathSegment` 值。字段名和 map 位置对受信任的展示层可能有用，但默认格式化会刻意保持保守：`Display` 输出占位符，`Debug` 只报告形状而不报告字段内容。只有在适合披露时，受信任的调用方才显式选择 `ValidationPath::render`。
简单 ASCII 标识符仍以点号连接路径；其他字段名显示为经过 JSON 转义的 `["..."]` 片段。例如，`a.b` 与 `["a.b"]` 表示不同的结构。
`Field` 和 `with_field` 只接受 `&'static str`，避免意外保留普通运行时键。这个类型不能证明静态字符串的来源；调用方仍应只传入声明字段名，并用不保存键文本的 `MapEntry` 表示运行时 map 位置。
`ValidationPath::concat` 直接拼接路径片段，不渲染或解析字符串。`ViolationDraft` 路径相对于当前校验目标。传给 `record_outcome` 的出现路径是无效结果中各违规项路径的基路径；违规项的根路径表示出现位置本身。先决条件证据保留原始绝对路径。

执行错误的路径采用另一套约定。`ExecutionError::with_path` 会替换错误路径，不会拼接路径。绑定校验上下文按槽位原样保存调用方提供的依赖路径；未提供路径时默认返回根路径，但这不代表依赖就是当前目标或报告根。直接调用 `BoundValidator` 时，适配器错误路径原样返回。模型集成层将普通规则错误路径解释为相对于当前目标；依赖错误必须携带该规则已声明的槽位名称，并使用该依赖自己的坐标系。模型层按名称匹配已声明槽位，保留该槽位的对象导航元数据，不把目标路径前缀加到依赖路径上。例如，目标 `profile.confirmation` 依赖 `profile.email` 时，依赖错误应位于 `profile.email`；外部 `..` 依赖的 `nickname` 错误仍以 `nickname` 作为属性路径，并单独保留 `..` 对象导航。未知依赖名称不会匹配任何槽位，也不会取得依赖导航元数据。

`ValidationValue` 和验证参数都是借用视图，其 `Debug` 实现会隐藏名称和值。`BindError` 可以保存参数名或依赖名称，但不保存参数值。

报告与普通错误格式化不会自动暴露原始输入。`ExecutionError::with_trusted_source` 可以保留任意拥有型原因，`trusted_source()` 则显式将其提供给可信调用方。使用方负责不把敏感原因传播到日志或客户端。公共 `Display`、`Debug` 和标准 `Error::source()` 不暴露所保留的原因。`ViolationParam` 是受限的诊断参数词汇，只限制表示形式，不能证明来源：来自规则配置的 `Unsigned(minimum)` 可以使用，来自被拒绝输入的 `Unsigned(rejected_number)` 不可以使用。`Token` 的 `'static` 生命周期也不能证明其来自可信声明。调用方不得放入被拒绝输入或由其派生的敏感值。

原始被拒绝输入绝不能复制到违规项中，或插入普通公共错误格式化内容。由于显式保留的执行错误原因可以包含任意数据，调用方负责不把敏感原因传播到日志或面向客户端的输出。适配器应把领域错误映射为稳定代码和由调用方按披露策略选择的参数。

## 局部注册表与 inventory feature 边界

默认 feature 集为空。类型化验证、适配器、描述符、注册以及 `ValidatorRegistry::from_registrations` 始终可用。局部注册表是显式值，因此行为确定、易于在测试中隔离，也适合在同一进程中使用多套规则。

`inventory` feature 增加了 `register_validator!`、链接时注册工厂以及进程级的 `ValidatorRegistry::try_global` 和 `global` 访问器。它只改变发现方式，不改变验证器、签名、绑定或执行契约。不需要进程级发现的代码不应启用该 feature。

## 线程与所有权假设

验证过程同步执行。输入、参数字符串、依赖值和上下文在调用期间均被借用；本 crate 不克隆或保留输入值。预备验证器以 `Arc<dyn PreparedValidator>` 持有，且 `PreparedValidator` 要求 `Send + Sync`。因此，项目提供的适配器要求被存储的验证器和回调闭包（包括领域调用闭包与错误映射闭包）满足线程安全界限。领域错误会在同步调用期间创建并立即映射，临时错误值本身无需满足 `Send` 或 `Sync`。只有显式保留在 `ExecutionError` 中的可信原因才受其自身的 `Send + Sync` 约束。

注册表仅拥有按稳定 ID 排序的轻量注册值 boxed slice，并通过二分查找定位。注册使用的描述符、签名、依赖规范、ID 和注册来源字符串均为静态值。`BoundValidator` 拥有指向预备实例的 `Arc`，并复制所选静态签名和规则 ID，因此无需重新准备即可克隆。

本 crate 不假设任何异步运行时，也不执行内部并行调度。

## 演进规则

- 计划演进的公共 enum 使用 `#[non_exhaustive]`；下游 match 必须保留通配分支。兼容版本可以新增 variant。
- 稳定的验证器 ID 和违规项代码属于协议标识符。只有制定明确的消费者迁移方案后才能修改或删除。
- 将签名输入形状和依赖槽位视为类似 ABI 的契约。即使源码仍能编译，重排、删除或修改槽位也需要协调版本。
- 通过公共参数词汇和类型化读取器方法添加新的参数种类，同时保留重复检测、一次性消费与未知参数拒绝行为。
- 扩展适配器时，不得削弱输入检查、依赖检查、验证结果不变量或脱敏保证。
- 将可选发现机制保留在 feature 之后。新的发现机制不能让直接验证或局部注册表依赖全局可变状态。
- 除非未来的公共设计为遍历和编排策略建立了独立边界，否则继续把这些策略留在本 crate 之外。
