# LifeOperator（生命算子：受控自构造通用目标机与运行时）

**兼具确定性铁骨与受控接触结生长、跨日促成变异及 `.lo` 代码冻结审计的通用程序运行时（`v0.3.0-alpha.1`）**

**作者与联系邮箱**：翁舸华（Gehua Weng，西湖大学汤超实验室） · **`wenggehua@westlake.edu.cn`**

[English](README.md) · [简体中文](README.zh-CN.md) · [长远愿景](VISION.md) · [架构与数学规范](ARCHITECTURE.md) · [学术谱系对标](docs/related_work.md) · [科学边界与非主张声明](docs/non_claims.md) · [演进路线图](ROADMAP.md)

---

## 一、 这是一台怎样的机器？（“默认铁骨确定 + 开放关节受控生长”）

没有任何工业界开发者或科研人员能接受一台“在后台偷偷乱改已写好程序、出了错无法复现”的黑盒机器；但与此同时，传统软件在编译期把所有模块边界焊死——当独立封装的部件在现场相遇或发生内部编码漂移时，要么靠人工拆开黑盒重写脆弱胶水，要么让大模型 Agent 永久驻留主循环消耗 `~10^5` 级算力却留不下任何可复用的物理回路。

**LifeOperator (`v0.3.0-alpha.1`)** 是一个位于用户态运行时层（类比 BEAM/Erlang、JVM/Graal 或 WASM Component Runtime）的**受控自构造通用目标机**，严格遵守三条工程铁律：

1. **零故事专用指令 + 困惑驱动简约阶梯（`L0 → L1 → L2`）**：
   - 内核与 IR **彻底清零任何演示专用原语**：所有 `.lo` `Unit` 均编译为领域无关的通用状态机指令集（`set / emit ... after / if / hesitate_if / on_signal / invoke pin|follow / repeat` + 对偶数/`i128` 精确代数图 `OpGraph`）。
   - **无困惑绝不乱动**：`frustration_count == 0` 时执行 **`0` 次探针、`0` 次结构生长**。仅在授权接触结发生真实受挫后，构造器才在可无损回滚的 **`ShadowSpace` 检查点**内沿简约阶梯自下而上搜索——当邻居无共享冲突时自动停在 **`L0`（零传感器 5-op 开环校准序列）**；仅当盲目写动作会踩碎共存拥有者的在途承诺（`Promise`）且被动表面读数恒为 `"ONLINE"` 时，才升至 **`L2`（非破坏性主动探测感官 + 原始回波中间抽头 `raw_echo_tap`）**。
2. **程序员显式掌握三种绑定意图（`replay` · `pin` · `follow`）+ 一致切面冷快照 + `.lo` 透明导出**：
   - **`replay`**（`ReplayTape`）：从包含**在途飞行延迟消息 $Q_{uv}(K)$** 的 Chandy-Lamport 一致切面快照出发，位级精确重演昨天的完整行为；
   - **`pin`**：锁死经人工审计的固定修订版（`0` 自修改），同时自动核验外部边界见证——一旦外部伙伴在线翻转 `0/1` 或回波极性，**绝不静默吐出反号错结果**，当场显式返回 `AssumptionInvalidated` 告警；
   - **`follow`**：授权运行时维持外部现实效果——遇到在线极性漂移时安全刹车（`Hesitate`，`0` 踩坏邻居），在影子沙箱重校准 `rev = 2` 后自动恢复 `100%`；
   - **`lifeop inspect / freeze`**：任何运行期长出的器官随时反编译为清晰可读的标准 `.lo` 源码，可直接纳入 Git 审查并在关闭生长器的全新环境中作为静态包独立重装运行。
3. **跨日促成变异（Facilitated Variation / Exaptation：留下活体中间抽头，而非仅缓存 1-Bit 答案）**：
   - 第 1 天任务在三态共享器官（`BUSY / COLD / PRIMED`）上仅需 1-bit 二值判断（“此刻是否忙”），将 `COLD` 与 `PRIMED` 粗合并为 `1`。只缓存第 1 天 1-bit 输出或平面 I/O 日志的基线在第 2 天紧探针预算（`<= 10` 次试探）下无法分清 `COLD` 与 `PRIMED`；而 LifeOperator 因保留了**仍在工作的非破坏性探测回路及其可接入的中间抽头 `raw_echo_tap`**，第 2 天未知新程序借中间抽头再长一步（`TapExaptation`）即可 `100%` 精准分流，同时对第 1 天回波不携带的正交隐藏属性诚实返回 **`CalibrationFailed`（`0%` 虚假捷径）**。

---

## 二、 60 秒亲手验证：双日促成变异、在线极性翻转与 `.lo` 源码反编译

```bash
# 1. 运行 v0.3 双日促成变异 + 冷检查点 + 三类继承情境 + 同一实例在线极性翻转 (`pin` vs `follow`)
cargo run --release -p lo-cli -- run packages/facilitated_two_day

# 2. 将运行期在接触结 J_SHARED 自发长出的器官反编译为可读 .lo 源码（或 freeze 冻结落盘）
cargo run --release -p lo-cli -- inspect packages/facilitated_two_day
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED

# 3. 运行多随机种子全套证伪基准并启动零构建可视化检视器 (http://127.0.0.1:8765)
cargo run --release -p lo-cli -- bench --seed 20261209 --trace-dir viz/traces
cargo run --release -p lo-cli -- serve 8765
```

---

## 三、 硬核对照基线与负边界实测表（`lifeop bench --seed <S>`）

| 实验维度 / 证伪控制 | 实测结果（多随机种子一致通过） | 公平外部基线与诚实负边界 |
| :--- | :---: | :--- |
| **无受挫静默 & 无共享 `L0` 极简退化** | `frustration == 0`：**`0` 探针、`0` 新增单元** · 无共享邻居：自动停在 **`L0`（`<= 5` 探针、`0` 传感器）** | 无共享时与 5-op 开环在线自校准器打平，绝不强行长多余感官 |
| **第 1 天共存共享不踩踏（`Owner_B` 在途 `Promise`）** | LifeOperator `L2`：**`0` 次踩坏 `Owner_B`**，可用窗口 **`100.0%`** 成功 | 盲开环自校准基线因不先探测直接重置状态，踩碎 `Owner_B` 在途工作（**违规 `> 0`**） |
| **在途飞行消息冷快照恢复（Chandy-Lamport Cut）** | 延迟消息飞行途中（$Q_{uv}(K) \ge 1$）序列化落盘 $\to$ 冷重启 **`100%` 位级无损** | 验证跨进程关机重启后因果链与已长出器官完整续跑 |
| **第 2 天紧预算（`<= 10` 探针）三类诚实情境** | **情境 A**（直接复用）：`0` 探针 **`100%`** · **情境 B**（`TapExaptation` 借 `raw_echo_tap`）：`<= 10` 探针 **`100%` 精确命中**（第 1 天业务保持 **`100%`**） | 冷启动重搜：**`QuotaExceeded` 耗尽失败** · 1-Bit 缓存基线：**`50.0%` 冷态误提交** · **情境 C**（正交属性 `b_thermal_grade`）：诚实报 **`CalibrationFailed`（`0%` 增益）** |
| **同一运行 `Space` 在线极性翻转（`pin` vs `follow`）** | **`pin`**：当场报 **`AssumptionInvalidated`（`0` 静默反号错写）** · **`follow`**：安全刹车 $\to$ 重校准 `rev=2` 恢复 **`100.0%`** | 同时通过 **`ReplayTape`** 确定性重演与 **`freeze` 静态 `.lo` 包独立重装（`100%`）** |
| **核心 6 把铁尺与经典套件（`01`–`03`）** | 后挂载 `C → D` 二阶继承 **`100%`**、$d=35\text{ms} > W=20\text{ms}$ **`TraceExpired`**、外科切除 **`100% → 0% → 100%`** | `TutorSession::detach`（稳态 `0` 大模型调用）、4 执行器零空间（`< 1e-12`）、`> 2^53` `i128` 精确格点 |

---

## 四、 构建与 Python C-ABI SDK（`0.3.0a1`）

```bash
# 1. 全工作区 9 个 crate 零警告测试（Ampere/A100 集群可加 `--features cuda`）
cargo test --workspace

# 2. 构建 C-ABI 动态库并验证零依赖 Python SDK（含双日会话执行与 .lo 源码反编译检查）
cargo build --release -p lo-ffi
pip install ./python
python3 python/examples/custom_python_tutor.py
```

---

## 联系与开源协作

诚挚欢迎学术界与工业界同行提交**证伪反例挑战**、新 `.lo` 模块包或架构评审意见（详见 [`CONTRIBUTING.md`](CONTRIBUTING.md)）。

- **维护者与联系邮箱**：**`wenggehua@westlake.edu.cn`**（翁舸华，西湖大学汤超实验室）
- **开源许可**：[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE) 双许可。
