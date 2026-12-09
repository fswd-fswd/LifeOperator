# LifeOperator（生命算子运行时）

**面向自演化程序的活体运行时与操作内核（A Living Runtime & Operating Kernel for Self-Evolving Programs）**

[English](README.md) · [简体中文](README.zh-CN.md) · [十年宏大愿景](VISION.md) · [架构与数学形式化](ARCHITECTURE.md) · [学术谱系对标](docs/related_work.md) · [科学边界声明](docs/non_claims.md) · [演进路线图](ROADMAP.md)

---

## 核心命题：为什么今天需要一个新的运行时层？

当代计算体系被撕裂成了两个彼此无法真正融合的极端：

1. **传统系统软件（`POSIX / 调用栈程序`）**：精确、极速（纳秒级）、可组合，但每一次函数 `return` 都在销毁局部生命，每一个 `interface` 都在编译期把系统未来可能暴露的自由度彻底焊死。一旦外界出现设计者未曾预见的新耦合需求，只能停机由人类重写代码。
2. **现代大模型与神经网络（`冻结权重 + LLM Agent 循环`）**：具备开放场景的泛化与试探能力，却把“适应”做成了离线重训或永久在线的慢思考解释器——哪怕面对第 10,000 次完全相同的任务，依然在消耗 `~10^5` 量级的推理算力，无法像生物运动皮层（Kawai & Ölveczky 范式）那样把慢速探索**内化结晶**为无需导师参与的高速本能组织。

**LifeOperator** 处于与 **BEAM (Erlang)**、**Smalltalk**、**WASM** 同级的**活体运行时层（Living Runtime Layer）**：它直接复用宿主硬件与操作系统驱动（Linux / Windows / NVIDIA CUDA），而在运行时边界内部，用**四大一等公民原语**彻底重构了状态、代码、契约与发育生命周期：

- **`Space` 与 `Fiber`（持续场与隔离经验纤维）**：告别用完即毁的栈帧。状态驻留在带因果溯源锥（`ProvenanceCone`）与多时间尺度痕迹（`TemporalTrace`）的 `Value` 格（Lattice）中；并发任务运行在严格隔离的 `Fiber`（**0.0% 跨纤维串扰**）上，并支持中途显式交接（`handoff_fiber`）。
- **`Operator`（统一透明双模图 IR `lo-ir`）**：人类精确算子（`Rigid`）、局部可塑学习器（`Plastic`）与结晶快路径（`Crystallized`）共享同一套自带前向对偶数（Dual-Number）精确雅可比矩阵的透明图中间表示。
- **`Promise` 与零空间生长（承诺守恒与各向异性成熟）**：系统对既有调用方立下的不变量承诺被表达为 $P(x) = c$。内核在无人干预的情况下通过 Gram-Jacobi SVD 计算承诺零空间投影 $\mathbf{P}_{\text{null}} = I - J_P^\dagger J_P$，自动诞生满足 **$J_P v = 0, J_Y v \neq 0$** 的正交可控新自由度；当新旧诉求在数学上不可调和时，在破坏发生前触发 **`Copy-on-Conflict`（冲突分叉成种）**。
- **`Tutor → Crystallize → Detach`（导师引导 → 影子反事实结晶 → 物理卸载）**：慢导师（Python 规则、搜索器或外部 LLM）只在克隆出的 `ShadowSpace` 中做反事实扰动试探，剔除伪相关特征并提炼最小因果守卫（Minimal Guard），编译为带 `SideExit` 安全刹车的 `CrystallizedTree`，随后**物理卸载导师句柄（`0` 次后续导师调用）**。遇到分布外样本时自动触发 `Hesitate` 刹车（**0 次脏写破坏**），并支持在线挂载侧分支增量生长。

---

## 30 秒快速上手

整个核心工作区基于稳定版 Rust 构建，**零沉重第三方框架依赖**（仅使用 `serde` 与 `serde_json`；开启 `--features cuda` 可直接编译 `sm_80` NVIDIA A100 原生加速核函数）。

```bash
# 1. 运行全工作区单元测试与不变量校验
cargo test --workspace

# 2. 运行三大旗舰生命体（Organisms）并导出可视化轨迹
cargo run --release --bin lifeop -- demo all --trace-dir viz/traces

# 3. 执行完整确定性可证伪评测套件
cargo run --release --bin lifeop -- bench --seed 20261209 --out benchmarks/reports/falsification_v0.1.0_seed_20261209.json

# 4. 启动零构建交互式浏览器检查器（http://127.0.0.1:8765）
cargo run --release --bin lifeop -- serve 8765
```

在 NVIDIA A100 集群上启用 CUDA 原生核函数校验（CPU vs GPU `< 1e-5` 数值等价测试）：
```bash
cargo test --workspace --features cuda
```

通过零依赖 Python SDK（`ctypes` C-ABI 进程内微秒级调用）接入自定义 Python 导师：
```bash
cargo build --release -p lo-ffi
python3 python/examples/custom_python_tutor.py
```

---

## 三大旗舰生命体实证结果摘要

1. **[`01_living_tools`](organisms/01_living_tools/README.md)（活体工具：反事实剔除伪相关与导师物理卸载）**
   - 训练样本故意注入 100% 伪相关干扰项（`/appearance/ink_color` 与历史样本格式一一绑定）以及密封密钥（`Sealed signing_private_key`）。
   - 无反事实基线在墨水颜色解耦后准确率跌至 **`62.5%`**；LifeOperator 在 `ShadowSpace` 中自动剔除伪相关字段，**物理卸载导师后第三方调用准确率达 `100.0%`（导师调用 = `0`，稳态开销 `11.0` ops/req，盈亏平衡点 `n* = 1.3` 次请求，密钥泄漏 = `false`）**；遇到未见过的 `"Tokyo"` 自动触发 `Hesitate` 安全刹车（脏写 = `0`），增量挂载侧分支后恢复 **`100.0%`**。
2. **[`02_promise_growth`](organisms/02_promise_growth/README.md)（承诺零空间生长、多调用方共生与冲突分叉）**
   - 四执行器光学平台锁定 `Roll == 0, Pitch == 0` 承诺后，内核自动发掘 **2 个正交涌现控制端口**，多调用方同时操控时水平承诺残差 **`0.00`（`< 1e-12`）**；离散序列 `[100, 104, 108]` 自动有理化发现精确整数格方向 `[2, 1, 0]`（零误差调控至 `[88, 98, 108]`）；不兼容承诺触发 `Copy-on-Conflict` 安全分叉（父空间保持 `3.000m`，子分支演化至 `3.800m`）；纯硬币噪声自动触发凋亡（`0` 个伪端口）。
3. **[`03_species_ladder`](organisms/03_species_ladder/README.md)（同一内核物理法则上的物种能力涌现阶梯）**
   - 在完全相同的 `lo-kernel` 物理底座上声明三种生物蓝图：`ReflexOnly`（即时反射 `100%`，延迟记忆仅随机水平 `33.3%`）→ `MemoryAndPrediction`（涌现延迟记忆 `100%` 与危险刹车 `100%`，但在 $>2^{53}$ 的 64 位奇数步长整数序列上受限于 `f64` 精度跌至 `50.0%`）→ `CognitiveToolUser`（耦合一等公民边界器官 `ExactRegisterDevice` 并跨越 `handoff_fiber`，在 $>2^{53}$ 的 64 位大整数外推上达到 **`100.0%`**，跨纤维泄漏 **`0.0%`**）。

---

## 开源协作与双许可

本项目遵循严格的科学诚实原则（详见 [`docs/non_claims.md`](docs/non_claims.md)），采用 Rust 社区标准的 **[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)** 双重开源许可。欢迎提交新生命体（Organisms）、RFC 架构提案或反例证伪挑战（见 [`CONTRIBUTING.md`](CONTRIBUTING.md)）。
