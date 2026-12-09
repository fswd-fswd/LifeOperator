# LifeOperator（生命算子自构造运行时）

**面向承诺守恒与自构造演化的实验性程序运行时内核（`v0.2.0-alpha` 研究预览版）**

**作者与联系邮箱**：翁舸华（Gehua Weng，西湖大学汤超实验室） · **`wenggehua@westlake.edu.cn`**

[English](README.md) · [简体中文](README.zh-CN.md) · [长远愿景](VISION.md) · [架构与数学规范](ARCHITECTURE.md) · [学术谱系对标](docs/related_work.md) · [科学边界与非主张声明](docs/non_claims.md) · [演进路线图](ROADMAP.md)

---

## 核心技术问题与 `v0.2` 突破

传统软件在编译期把模块边界焊死：当独立编写的 **`Unit A`** 与 **`Unit B`** 在运行期相遇，且 **`Unit B`** 将关键就绪位封装在私有单元中（其公开被动状态始终显示为 `"IDLE"`）时，后挂载的第三方 **`Unit C`** 若不依赖人类工程师拆开 `B` 的私有实现手写脆弱胶水代码，就无法可靠协同两者。与此同时，把大模型 Agent 永久留在执行主循环中又会在常规调用上持续消耗巨量推理算力。

**LifeOperator (`v0.2.0-alpha`)** 以统一的运行时一等公民 **`Unit`** 为基石——**人类挂载的 `.lo` 模块包**与**运行期在接触结（`Junction`）自发长出的回路**是完全同构的 `Unit` 对象：

1. **零上帝视角的接触结生长与“动作化为新感官”（`lo-kernel` + `lo-constructors`）**：构造器绝不持有 `&mut Space`，也绝不能读取邻居的私有状态或内部代码，仅能通过严格受限的 **`JunctionView` + `ConstructCap`** 访问尚未物理过期的局部 `TemporalTrace`（$d \le W$）。当被动表面读数恒为 `"IDLE"` 时，接触结可将受控微探针动作（`UnitA::micro_ping`）及其延迟回波转化为**新感官（`ActiveProbeEcho`）**，分配局部记忆单元，锚定外部可检验后果（`EffectContract`）并长出闭环 **`Unit`**，同时严格维护原拥有者的动态目标跟踪承诺（**`ResponsivenessPromise`**）。
2. **跨尺度二阶继承与反号伙伴自动校准（`lo-lang`）**：在 `J_AB` 生长完成后才动态挂载的 [`03_consumer_c.lo`](packages/flagship_emergence/03_consumer_c.lo) 仅凭一行外部效果契约即可 `100%` 调用新能力，并进一步导出批处理 `Unit` 供二阶后挂载的 [`04_downstream_d.lo`](packages/flagship_emergence/04_downstream_d.lo) 组合使用；即便将 `UnitB` 替换为内部 `0/1` 编码彻底反号、回波符号重命名的 [`02_unit_b_inverted.lo`](packages/flagship_emergence/02_unit_b_inverted.lo)，`ConsumerC` 与 `DownstreamD` **零代码修改仍保持 `100.0%` 成功率**。
3. **精确 `i128` 承诺零空间（跨越 $2^{53}$）与所有权强制导师卸载（`lo-evolve`）**：完整保留代数零空间端口生成（$J_P v = 0, J_Y v \neq 0$）以及 `ShadowSpace` 反事实因果守卫提取与 `TutorSession::detach` 按值物理卸载（稳态 `0` 导师调用）。

---

## 60 秒运行旗舰遭遇实验：4 个独立 `.lo` 包、局部生长与外科切除验证

```bash
# 运行多包动态遭遇 + 主动探针感官生长 + 后挂载 C->D 二阶继承 + 外科切除实验
cargo run --release -p lo-cli -- run packages/flagship_emergence

# 运行内部 0/1 编码反号伙伴自动校准会话（03_consumer_c.lo 零修改）
cargo run --release -p lo-cli -- run packages/flagship_emergence/session_inverted_partner.lo
```

### 六把可证伪铁尺与手写全知适配器诚实成本对照（`lifeop bench`）

我们拒绝“自嗨式”评测，将手写全知适配器的稳态开销优势与脆弱性同台如实列出：

| 评测铁尺 / 对照基线 | 实测结果（`seed = 20261209`） | 证伪条件 |
| :--- | :---: | :--- |
| **1. 后挂载跨尺度递归继承（`A+B → J_AB → C → D`）** | 生长前 `0.0%` $\to$ `C` **`100.0%`** $\to$ 二阶 `D` **`100.0%`** | 若 `C` 需知晓私有细节或 `D` 无法复用 `C` 的导出能力则失败 |
| **2. 有限时延物理痕迹驱逐（$d > W$）** | $d=6\text{ms} \le W=25\text{ms}$：**成功生长** · $d=35\text{ms} > W=20\text{ms}$：**`TraceExpired`** | 若痕迹物理过期后仍能靠全局历史作弊长出回路则证伪 |
| **3. 动作化为感官（Active Sensing）** | 被动 `"IDLE"` 区分度 `0.0` $\to$ 主动 `ready_sense` **`100.0%`**（分配 `1` 单元） | 若不发射 `micro_ping` 即可区分隐藏状态则证伪 |
| **4. 原主动态目标权威与向下压力反馈** | 生长后 `Owner_A` 变目标跟踪 **`100.0%`** · 超载 `95Hz > 85Hz` **安全犹豫（`0` 脏写）** | 若生长回路锁死 `UnitA` 或超载时产生脏写则证伪 |
| **5. 内部 `0/1` 反号校准与无锚点诚实拒猜** | 反号伙伴替换后 `C` **`100.0%`** · 隐去外部见证时诚实返回 **`CalibrationFailed`** | 若写死 `0/1` 极性或在无外部锚点时伪造语义则证伪 |
| **6. 外科切除对照（Surgical Lesion）** | 健康 **`100.0%`** $\to$ 仅切除 `J_AB` 跌回 **`0.0%`** $\to$ 恢复后 **`100.0%`** | 若切除 `J_AB` 后 `C` 仍能独自成功则说明生长回路冗余 |

**手写全知适配器 vs. `J_AB` 生长回路诚实成本对比**：
- **手写全知适配器**（写死 `arm_gate(1)`，跳过微探针）：形成期 `0` 探针，稳态 **`5.0` ops/提交**（稳态算子开销更低），但依赖 `1` 项私有编码假设，切换至 `02_unit_b_inverted.lo` 后成功率直接跌至 **`0.0%`**；
- **LifeOperator `J_AB` 局部生长 `Unit`**：形成期 `14` 次有界局部探针，稳态 **`19.0` ops/提交**（含主动回波探测与闭环重验），**`0` 私有单元读取**，切换反号伙伴后无需修改消费者代码仍保持 **`100.0%`**。

---

## 构建、全套基准与交互可视化面板

```bash
# 1. 运行全工作区 9 个 crate 的单元、局部性、痕迹物理过期与反例测试（A100+ 可加 `--features cuda`）
cargo test --workspace

# 2. 运行 6 把铁尺 + 3 组经典有机体的完整证伪基准并导出可视化轨迹
cargo run --release -p lo-cli -- bench --seed 20261209 \
  --out benchmarks/reports/falsification_v0.2.0_seed_20261209.json \
  --trace-dir viz/traces

# 3. 启动零构建交互式可视化检查器（http://127.0.0.1:8765，支持在线点击“外科切除 J_AB”与拖动时延 d > W）
cargo run --release -p lo-cli -- serve 8765

# 4. 构建 C-ABI 动态库并验证零依赖 Python SDK（0.2.0a1）
cargo build --release -p lo-ffi
pip install ./python
python3 python/examples/custom_python_tutor.py
```

---

## 联系与开源许可

诚挚欢迎学术界与工业界同行提交**证伪反例挑战**、新 `.lo` 模块包或架构 RFC（详见 [`CONTRIBUTING.md`](CONTRIBUTING.md)）。

- **维护者与联系邮箱**：**`wenggehua@westlake.edu.cn`**（翁舸华，西湖大学汤超实验室）
- **开源许可**：[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE) 双许可。
