# Axon

Axon 是一个处于早期开发阶段的轻量 OpenAI/Codex 中转代理。

它通过 OpenAI OAuth 接入可用账号，对外提供统一的代理地址，并由管理后台维护账号状态。当前目标是先跑通最小链路，不做完整的商业网关。

> 当前状态：核心代码已经形成早期原型，但项目仍在起步阶段，接口、数据结构和部署方式都可能继续调整。请勿直接用于生产环境。

## 工作原理

```text
Codex / OpenAI-compatible client
              |
              | Bearer proxy token
              v
        Axon proxy routes
              |
              | select an enabled account
              | refresh OAuth token when needed
              v
      OpenAI / ChatGPT upstream
              |
              | streaming response
              v
            client

Administrator -> Axon Admin -> OpenAI OAuth -> PostgreSQL account storage
```

代理客户端不直接持有被托管账号的 OAuth token。它只使用 Axon 配置的代理访问 token；Axon 选择一个启用账号，将请求转发给上游，并把上游响应流返回给客户端。

## 当前已有

- OpenAI OAuth PKCE 授权、code exchange 和 token 刷新
- OpenAI 账号的新增、列表、重命名、启停、删除和连接测试
- 账号 token 与使用状态保存到 PostgreSQL
- 从启用账号中按最近使用时间、请求次数和 ID 选择代理账号
- token 临近过期时自动刷新；刷新失败时标记账号状态
- 独立 Bearer token 保护代理入口
- Codex Responses 请求与流式响应透传
- OpenAI-compatible Chat Completions 代理入口
- 静态模型列表接口
- React 管理后台中的 OpenAI 账号管理页面

当前代理入口：

| 方法   | 路径                                     | 用途                                    |
| ------ | ---------------------------------------- | --------------------------------------- |
| `POST` | `/backend-api/codex/responses`           | Codex Responses 代理                    |
| `POST` | `/backend-api/codex/responses/{subpath}` | Codex Responses 子路径代理              |
| `POST` | `/v1/chat/completions`                   | OpenAI-compatible Chat Completions 代理 |
| `GET`  | `/v1/models`                             | 获取当前内置模型列表                    |

完整接口说明见 [API_DOCS/openai_proxy.md](API_DOCS/openai_proxy.md)。

## 当前限制

- 目前只接入 OpenAI OAuth 账号，不是多供应商模型网关
- 账号选择只是轻量轮换，没有并发配额、权重、粘性会话或完整故障转移
- OAuth 临时会话保存在进程内存中，服务重启后需要重新发起授权
- OAuth token 当前保存在数据库明文字段中，尚未接入 KMS 或字段加密
- 没有计费、充值、订阅、额度管理、审计日志或租户隔离
- 管理接口依赖项目现有的外部 JWT Auth 服务
- 代码中已有图片模型连接测试能力，但它不是通用图片代理协议
- 当前仓库没有覆盖代理核心链路的自动化测试，也没有在本文档更新时做线上 OpenAI 端到端验证

## 技术结构

- `backend/`：Rust、Axum、SeaORM 和 PostgreSQL；负责 OAuth、账号管理及请求转发
- `frontend/apps/admin/`：React 管理后台；维护和测试 OpenAI OAuth 账号
- `frontend/apps/web/`：模板保留的普通用户端，目前不是代理核心入口
- `API_DOCS/`：项目唯一的 API 文档目录
- `temp/DEVELOPMENT_DOCS/`：当前功能的前后端设计记录
- `AI_PROTOCOLS/`、`frontend/AGENT_PROTOCOL/`、`backend/AI_PROTOCOLS/`：脚手架保留的 AI 开发流程，不代表 Axon 的产品原理
- `manager/`：本地管理前后端进程的 Rust CLI，通过 `cargo manage` 调用

## 本地启动

### 环境要求

- Rust 工具链
- Node.js 20 或更高版本
- pnpm 10
- PostgreSQL；也可以让项目脚本通过 Docker 启动本地 PostgreSQL
- 可用的 JWT Auth 服务，用于登录管理后台和调用管理接口
- 能够访问 OpenAI OAuth、ChatGPT 和 OpenAI API 的网络环境

### 1. 初始化配置和前端依赖

```bash
cargo manage init-env
```

该命令会初始化后端配置、安装前端依赖并生成前端环境文件。它会用示例文件重新写入 `backend/.env`、`backend/config/services.toml` 和前端 env；如果这些文件已有本地配置，请先备份或跳过这一步。

至少检查 `backend/config/services.toml` 中的以下配置：

```toml
[openai_proxy]
access_token = "replace-with-a-private-proxy-token"
upstream_base_url = "https://chatgpt.com"
platform_base_url = "https://api.openai.com"
oauth_redirect_uri = "http://localhost:1455/auth/callback"
```

同时确认数据库地址、JWT 验证服务地址，以及 `frontend/.env.development` 中的后端与 Auth 代理地址符合本机环境。不要提交真实 token 或账号凭据。

### 2. 准备数据库

```bash
cargo manage backend setup-db
```

也可以分别执行：

```bash
cargo manage backend db-up
cargo manage backend migrate
```

### 3. 启动后端和管理后台

```bash
cargo manage backend start
cargo manage frontend admin start
```

后端默认监听 `http://127.0.0.1:19878`。管理后台的实际地址以启动命令输出为准。

日志写入 `temp/logs/`。查看或停止进程：

```bash
cargo manage backend status
cargo manage frontend admin status

cargo manage backend stop
cargo manage frontend admin stop
```

## 最小调用示例

配置至少一个可用的 OpenAI OAuth 账号后，可先检查代理鉴权和模型列表：

```bash
curl http://127.0.0.1:19878/v1/models \
  -H 'Authorization: Bearer replace-with-a-private-proxy-token'
```

Codex 客户端应把服务地址指向 Axon，并使用同一个代理访问 token。请求到达 Axon 后，真实的 OpenAI OAuth 凭据由服务端选择和维护。

## 开发文档

- [后端设计](temp/DEVELOPMENT_DOCS/backend/openai_codex_proxy_design.md)
- [管理后台设计](temp/DEVELOPMENT_DOCS/frontend/openai_account_management_page.md)
- [API 总览](API_DOCS/README.md)
- [OpenAI Proxy API](API_DOCS/openai_proxy.md)

仓库中的示例需求和通用协议来自项目脚手架，只用于指导后续开发；判断功能是否存在时，应以当前源码、migration 和测试结果为准。
