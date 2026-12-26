# Elfofera API

EOE 时间线、作品和录播资料的只读查询 API。仓库只维护当前可发布资料和运行代码；整理过程、原始来源与历史批次保存在本机备份，不作为运行时依赖。

## 当前范围

- `data/calendar/confirmed/`：构建使用的确认资料。
- `dist/`：生成的快照、契约和发布包，不提交 Git。
- `rust/`：资料模型、关联索引、查询、Axum 接口和构建入口。
- `docs/`：当前业务规则与修订流程。

数据覆盖事件、计划、表演、作品和录播。它是当前确认子集，不宣称历史零遗漏。歌曲主要来自明确切片、合集分 P 和多来源曲目资料；录播每场保留一个主要可用版本。

## 开发环境

Rust 负责资料编译、查询、HTTP、契约和测试，依赖由 `Cargo.lock` 固定。应用版本只声明在 `Cargo.toml`。在 NAS 直接使用系统提供的 Rust 工具，其他环境可运行 `nix develop ../../infra#elfofera-api --override-input elfofera-api .`。

```sh
./scripts/check.sh
```

`scripts/check.sh` 运行 Rust 格式、严格 Clippy、集成测试和全量资料构建；检查与发布独立于 fleet。

## 资料构建与运行

`cargo run --locked -- build` 读取整个确认目录，通过严格 Rust 类型与业务规则校验资料及关联，生成包含排序、检索和关联索引的只读快照 `dist/archive.json`、`dist/openapi.json`
、`dist/tools.json` 和 `dist/members.json`。范围来自资料本身，不另设导入日期边界。API 启动时加载并校验
只读快照、建立内存索引后才监听；无数据库服务、运行时导入或状态迁移。

```sh
cargo run --locked -- build
cargo run --locked --release -- serve --snapshot dist/archive.json
curl --fail http://127.0.0.1:3000/health
```

`.local/`、登录状态和研究备份均被 Git 忽略。默认监听 `127.0.0.1:3000`，可用 `serve --listen <地址:端口>` 显式指定。信号处理器和快照就绪后才监听，SIGINT／SIGTERM 触发最长 10 秒的优雅退出。
`rust/model.rs` 定义确认资料，`data.rs` 读取与校验关联并预先建立日期与关联索引、搜索文本和中文排序；
`queries.rs` 查询，`views.rs` 投影公开字段。`contract.rs` 的 Rust 输入类型同时用于请求校验、OpenAPI 和工具契约。

## API

- `GET /health`
- `GET /v1/timeline?from=&through=&member=&include=`：聚合最多 31 天的事件、计划、表演、录播和日程变更
- `GET /v1/works?q=&artist=&limit=&offset=`：分页搜索歌曲或原唱
- `GET /v1/works/{workId}/history?from=&through=&member=&limit=&offset=`：分页查询已确认表演历史
- `GET /v1/works/{workId}/statistics?from=&through=`：查询作品总次数与各成员署名次数
- `GET /openapi.json`

AI 查询接口的参数、返回结构和示例见 [AI 查询接口](docs/ai-api.md)。

公开服务为 `https://elfofera.com`。应用仓库构建并发布 API、确认资料和契约的同一版本；
`ooaaqq/nixos-server-fleet` 只锁定 release、配置 HTTPS 和 AstrBot 查询插件。

`rust/contract.rs` 导出四个 AstrBot 工具契约，可选 HTTP 参数转换为显式 nullable 工具参数。
`elfofera-api contract --output <目录>` 独立生成契约、OpenAPI 和成员映射，不读取确认资料。`cargo run --locked -- build` 同时生成资料快照与契约。

`dist/tools.json` 是构建产物，不提交 Git；fleet 插件直接消费同一个 release 的产物，避免手工副本。
插件只维护工具注册和 HTTP 传输，不重复维护字段规则。

更新资料时按 [最新数据更新规则](docs/design.md#最新数据更新) 核对动态、投稿与回放，
然后运行 `./scripts/check.sh`，验证实际日期与关联。

## 数据备份

完整整理资料位于 NAS `~/.local/share/elfofera-api/.local/calendar-backup-*/`，包括原始来源、evidence、候选和审查过程。它们用于查证和修订，不提交 Git。仓库中的当前数据保留必要的来源 URL、BV 号、日期和定位摘要，足以支持 API 使用和后续定向修订。

更多规则见 [设计说明](docs/design.md)、[数据说明](data/calendar/README.md) 和 [确认资料说明](data/calendar/confirmed/README.md)。

## 发布

在 `Cargo.toml` 声明应用版本，提交后推送与版本一致的 `vX.Y.Z` tag。
GitHub Actions 使用稳定 Rust，运行全部检查后由待打包的发布二进制生成资料和契约，生成
`elfofera-api-X.Y.Z-x86_64-linux.tar.gz` 和 SHA-256，再创建 GitHub Release。
包内包含 `bin/elfofera-api`、`share/elfofera-api/archive.json` 和 `contract/`；
契约位于 `share/elfofera-api/` 下。包面向 Ubuntu 24.04 glibc，消费方适配加载器。
发布 tag 和资产不覆盖，修正时递增版本。生产只消费已发布资产，不从源码构建。

依赖由用户按需统一维护，使用 Cargo 和 Nix 原生工具，覆盖 Rust 依赖、锁文件、工具链和 Actions。默认跟进最新正式版，跨主版本升级同步调整调用方和配置；部署版本与哈希保持锁定。

## Nix

`nix build ../../infra#elfofera-api --override-input elfofera-api .` builds the server and exports the generated API contract in `result/share/elfofera-api/contract`. The package’s `contract` attribute builds directly from the executable. AstrBot can consume the schema without building the data snapshot. Packaging the API checks that both commands produce identical contract files.

NixOS 可导入 `module.nix` 并启用 `services.elfofera-api.enable`。服务在回环地址监听，`port` 默认 3000，`healthPath` 为只读探针路径。快照来自同一软件包。

## 数据维护

### 设计原则

- 工具链持续跟随当前版本，不保留历史兼容层；直接转换确认数据并同步修改调用方，删除旧字段、双读和兼容分支。
- 应用是只读资料编译器与查询 API：构建负责解析、业务校验和确定性快照，服务只读取快照并建立索引。
- 日期、身份、状态、关联和动作使用显式类型；业务字段不进入任意 JSON 扩展容器，未知字段在入口拒绝。
- 每条公开记录有稳定身份；索引、统计与公开投影使用同一套事实和归属规则。
- 接口与调用方一起重构，删除无用字段、别名、流程和配置。
- 函数按职责直接组织；不为未来复用预建通用 Repository、Service、依赖注入或插件框架。
- 外部输入在入口校验，内部优先依赖推导类型。类型断言必须有具体理由。
- 错误在实际故障边界暴露，不用猜测值、宽松解析、统一重试或 fallback 掩盖失败。
- 外部请求设置超时；只有可安全重复且有明确收益的暂时性故障允许有限重试。

### 数据边界

- `data/calendar/confirmed/` 是应用构建的唯一资料输入。
- 当前数据保留必要的来源 URL、BV 号、日期和定位摘要；原始 evidence 不在仓库。
- 同名不同作品保留独立 ID；计划、取消、改期和实际事件分别保存并关联。
- 录播按 BV 记录，每场保留一个主要可用版本即可。
- 歌曲优先采用明确切片、合集分 P 和多来源曲目资料，不从整场录播推导完整歌单。
- 粉丝二创不进入正式作品和表演清单。
- 缺少非关键作者信息不阻塞发布；只有会改变日期、场次、身份、作品或可用性的歧义才需要处理。

### 修改和检查

修改前检查工作树并保留无关改动。数据变更后运行：

```sh
./scripts/check.sh
```

检查优先覆盖实际 Rust 校验、索引、查询和 HTTP 行为，资料断言不替代行为测试。构建产物、契约与调用方一起验证。

文档变更核对链接、命令和路径。发布数据的原始查证在本机备份中完成，仓库只提交最终确认结果和必要来源摘要。
