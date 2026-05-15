# OpenAI Proxy API

本模块提供内部自用的 OpenAI OAuth 账号管理和 Codex/OpenAI 代理能力。

## 配置

`backend/config/services.toml`:

```toml
[openai_proxy]
access_token = "dev-proxy-token-change-me"
upstream_base_url = "https://chatgpt.com"
platform_base_url = "https://api.openai.com"
oauth_authorize_url = "https://auth.openai.com/oauth/authorize"
oauth_token_url = "https://auth.openai.com/oauth/token"
oauth_client_id = "app_EMoamEEZ73f0CkXaXp7hrann"
oauth_redirect_uri = "http://localhost:1455/auth/callback"
request_timeout_seconds = 600
```

## 管理接口

管理接口前缀：`/api/admin/openai`

鉴权：需要后台 JWT。

### 1. 生成 OAuth 授权 URL

- 方法：`POST`
- 路径：`/api/admin/openai/oauth/authorize-url`

请求体：

```json
{
  "redirectUri": "http://localhost:1455/auth/callback"
}
```

响应 `data`：

```json
{
  "sessionId": "hex-session-id",
  "state": "hex-state",
  "authUrl": "https://auth.openai.com/oauth/authorize?..."
}
```

说明：

- `sessionId`、`state`、PKCE `code_verifier` 只保存在服务端内存中。
- 授权 session 10 分钟过期；成功 exchange 后立即清理。
- 服务端重启后未完成的授权链接会失效，需要重新生成。

### 2. OAuth code 换账号

- 方法：`POST`
- 路径：`/api/admin/openai/oauth/exchange`

请求体：

```json
{
  "sessionId": "hex-session-id",
  "code": "oauth-code",
  "state": "hex-state",
  "name": "my-openai-account"
}
```

响应 `data` 不返回 token：

```json
{
  "id": 1,
  "name": "my-openai-account",
  "status": "enabled",
  "email": "user@example.com",
  "chatgptAccountId": "acc_xxx",
  "planType": "plus",
  "tokenExpiresAt": "2026-05-14T12:00:00Z"
}
```

### 3. 账号列表

- 方法：`GET`
- 路径：`/api/admin/openai/accounts`

### 4. 更新账号

- 方法：`PATCH`
- 路径：`/api/admin/openai/accounts/{id}`

请求体：

```json
{
  "name": "new-name",
  "status": "enabled"
}
```

`status` 支持：`enabled`、`disabled`。

### 5. 删除账号

- 方法：`DELETE`
- 路径：`/api/admin/openai/accounts/{id}`

### 6. 手动刷新账号 token

- 方法：`POST`
- 路径：`/api/admin/openai/accounts/{id}/refresh`

### 7. 测试账号连接

- 方法：`POST`
- 路径：`/api/admin/openai/accounts/{id}/test`

请求体：

```json
{
  "model": "gpt-5.4",
  "prompt": "hi"
}
```

行为：

- 后端读取指定账号，必要时先刷新 OAuth token。
- 使用账号 access token 调用 `openai_proxy.upstream_base_url` 下的 `/backend-api/codex/responses`。
- 当 `model` 为 `gpt-image-*` 时，后端按 sub2api 的 OAuth 图片路径构造 Codex `image_generation` tool 请求，并返回可预览的 data URL 图片。
- 请求成功时更新账号最近使用时间和请求数。
- 上游返回 401 时标记账号为刷新失败。

响应 `data`：

```json
{
  "success": true,
  "model": "gpt-5.4",
  "output": "Hello!",
  "images": [],
  "statusCode": 200,
  "latencyMs": 1234
}
```

图片模型响应示例：

```json
{
  "success": true,
  "model": "gpt-image-2",
  "output": "revised prompt",
  "images": [
    {
      "url": "data:image/png;base64,...",
      "mimeType": "image/png"
    }
  ],
  "statusCode": 200,
  "latencyMs": 12000
}
```

## 代理接口

代理接口使用独立 token：

```http
Authorization: Bearer <openai_proxy.access_token>
```

### 1. Codex Responses

- 方法：`POST`
- 路径：`/backend-api/codex/responses`
- 子路径：`/backend-api/codex/responses/{subpath}`

转发到：

- `https://chatgpt.com/backend-api/codex/responses`
- `https://chatgpt.com/backend-api/codex/responses/{subpath}`

请求体、流式响应体原样转发。

### 2. Chat Completions

- 方法：`POST`
- 路径：`/v1/chat/completions`

转发到：

```text
https://api.openai.com/v1/chat/completions
```

### 3. 模型列表

- 方法：`GET`
- 路径：`/v1/models`

返回内置静态模型列表。

包含文本和图片测试模型，例如 `gpt-5.4`、`gpt-5.3-codex`、`gpt-image-1`、`gpt-image-1.5`、`gpt-image-2`。

## 错误响应

代理接口返回 OpenAI-compatible 错误结构：

```json
{
  "error": {
    "type": "authentication_error",
    "message": "Invalid proxy token"
  }
}
```
