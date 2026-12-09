# LifeOperator（生命算子运行时）

**面向承诺守恒与自演化程序的实验性运行时内核（`v0.1.0-alpha` 研究预览版）**

**作者与联系邮箱**：翁舸华（Gehua Weng，西湖大学汤超实验室） · **`wenggehua@westlake.edu.cn`**

[English](README.md) · [简体中文](README.zh-CN.md) · [长远愿景](VISION.md) · [架构与数学规范](ARCHITECTURE.md) · [学术谱系对标](docs/related_work.md) · [科学边界与非主张声明](docs/non_claims.md) · [演进路线图](ROADMAP.md)

---

## 核心技术主张

传统软件在编译期把接口自由度彻底焊死：**作者 A** 写好状态与守恒约束、**作者 B** 挂载下游计算后，**独立作者 C** 很难在不改写源码、不破坏既有不变量的前提下获得新的运行时操控句柄；而现代 LLM Agent 循环则在重复例行任务上永久支付高昂推理税，难以将试探经验内化为可验证的快路径代码。

**LifeOperator (`v0.1.0-alpha`)** 作为一份可独立构建与证伪的研究预览运行时，重点验证两条核心机制：

1. **运行中生成并可被第三方继承的操控端口（`Promise` 零空间 $\to$ 一等公民 `EmergentPort`）**：内核自动扫描 `Space` 中已挂载的下游算子与守恒承诺，在真实 `Fiber` 环境上下文下投影计算满足 $J_P v = 0, J_Y v \neq 0$ 的新操控方向（针对 64 位精确整数提供跨越 IEEE-754 $2^{53}$ 精度极限的纯 `i128` 整数格步进与校验），注册为受 `Charter` 权限约束的端口句柄供独立第三方安全调用。
2. **按值销毁所有权的导师结晶与卸载（`TutorSession` $\to$ `ShadowSpace` $\to$ `detach`）**：慢导师仅在隔离克隆的 `ShadowSpace` 中做反事实扰动以剔除伪相关特征，编译生成带 `SideExit -> Hesitate` 刹车的 `CrystallizedTree`，随后通过 **`session.detach(&mut space)` 按值移动并物理释放导师实例**，使稳态执行真正脱离导师（`0` 次后续导师调用）。

---

## 60 秒看懂核心招牌：三方独立作者的运行时能力继承

直接运行仓库内置的独立三作者接力示例：

```bash
cargo run -p lo-evolve --example three_author_inheritance
```

- **作者 A** 创建状态 `(x=2.0, y=3.0)` 并提交守恒承诺 `x + y == 5.0`（及密封密钥），并未预先定义任何操控端口；
- **作者 B** 独立挂载带普通环境增益参数 `ambient_gain = 1.0` 的下游算子 `out = ambient_gain * (x - y)`；
- **运行时自主发现**：调用 `discover_emergent_ports_from_space(&mut space, fiber, "emergent_handle", 1e-6)`，无需人工传入操控坐标列表或特制后果图，自动长出正交操控端口；
- **作者 C 受限继承**：仅凭单调衰减的 `OBSERVE | WISH` 权限安全调控状态 `(2.0, 3.0) -> (1.0, 4.0)`（作者 A 承诺残差 `0.00e0`，未授权调用方返回 `Err(PermissionDenied)`）。

### 免改 Rust 源码：直接编写并运行 `.lo` 声明式蓝图

任何外部开发者均可直接编写新的 `.lo` 蓝图并通过 `lifeop run` 编译执行（支持 `> 2^53` 大整数精确格点操控、多调用方权限委派与断言校验）：

```bash
cargo run --release --bin lifeop -- run organisms/01_living_tools/blueprint.lo
cargo run --release --bin lifeop -- run organisms/02_promise_growth/blueprint.lo
cargo run --release --bin lifeop -- run organisms/03_species_ladder/blueprint.lo
```

---

## 构建、可证伪基准与交互检查器

```bash
# 1. 运行全工作区单元测试与反例回归测试（Ampere/A100+ GPU 可加 `--features cuda`）
cargo test --workspace

# 2. 运行三组演示与完整可证伪基准套件
cargo run --release --bin lifeop -- demo all --trace-dir viz/traces
cargo run --release --bin lifeop -- bench --seed 20261209 --out benchmarks/reports/falsification_v0.1.0_seed_20261209.json

# 3. 启动零构建浏览器可视化检查器（http://127.0.0.1:8765）
cargo run --release --bin lifeop -- serve 8765

# 4. 构建 C-ABI 动态库并安装/验证零依赖 Python SDK
cargo build --release -p lo-ffi
pip install ./python
python3 python/examples/custom_python_tutor.py
```

---

## 实测证据分级（实测行为 vs 演示设定 vs 模型估算）

为保证科研严谨性，我们将所有数据严格区分为三类（详见 [`docs/non_claims.md`](docs/non_claims.md)）：

1. **已实测运行时行为（Measured Behavior）**：
   - **`> 2^53` 精确整数零精度损失**：在 $N = 2^{53}+1$ 及 $1.8 \times 10^{16}$ 奇数步长序列上，`0` 步与多步操控均保持 100% 位级精确（无 `f64` 舍入篡改）。
   - **反事实剔除伪相关与实测脏写对照**：在 32 组墨水颜色反转的第三方请求及未见 `"Tokyo"` 样本上，无反事实基线准确率跌至 **`62.5%`** 并在设备账本产生 **`13` 次实测错误写入**；LifeOperator 准确率达 **`100.0%`**，实测错误写入 **`0` 次**，密封私钥泄漏 **`false`**，挂载恢复会话后准确率 **`100.0%`**。
   - **所有权强制卸载校验**：省略 `TutorSession::detach` 会保持算子系留状态并持续计入导师调用导致基准失败；正常卸载后稳态导师调用为 **`0`**。
   - **空间自主扫描与多调用方共生**：四执行器光学平台自主扫描诞生 **2 个正交端口**，双调用方同时操控 Roll/Pitch 残差 **`0.00e0`**；冲突触发 `fork_on_conflict` 安全分叉（父空间 `2.000m`，子分支 `2.800m`）。
2. **当前基准设定（Benchmark Setup）**：
   - `v0.1.0-alpha` 内置确定性 `SchemaCounterfactualTutor`（在 12 张候选 IR 图上做影子反事实探测）以保证 100% 离线可复现；外部在线大模型 API 流式导师适配器规划于 `Roadmap M2`。
   - 小维稠密矩阵与 `i128` 格点由纯 Rust 求解器执行；`lo-cuda` 提供经 CPU/GPU `< 1e-5` 等价验证的 `sm_80` 批处理投影核（当坐标维数 $\ge 16$ 时自动路由调用）。
3. **成本摊销模型估算（Model Estimate）**：
   - 结晶快路径实测平均执行 **`11.0` IR ops/请求**；按单次慢导师推理 `5,000` 等效算子开销（含初始引导与 `"Tokyo"` 恢复两次导师会话）模型估算，回本请求数为 **`n* = 2.3` 次**。

---

## 联系与开源许可

非常欢迎学术同行与一线开发者提交**反例证伪挑战（Falsification Counterexample）**、新 `.lo` 蓝图或架构 RFC（见 [`CONTRIBUTING.md`](CONTRIBUTING.md)）。

- **作者联系邮箱**：**`wenggehua@westlake.edu.cn`**（翁舸华，西湖大学）
- **开源许可**：[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE) 双许可。
