# b23 Rust Worker

一个用 Rust 实现的 Cloudflare Worker，用来解析 `b23.tv` 短链，并安全地 302 跳转到 Bilibili 官方站点。

## 行为说明

请求形态：

```text
https://<your-worker>/<b23-path>
```

例如：

```text
https://example.workers.dev/abcd1234
```

Worker 的处理流程：

1. 从请求路径提取短链 path。
2. 请求 `https://b23.tv/{path}`，并设置 `redirect: manual`，不自动跟随跳转。
3. 读取上游响应里的 `Location`。
4. 只允许跳转到以下官方域名：
   - `www.bilibili.com`
   - `bilibili.com`
   - `m.bilibili.com`
5. 清洗查询参数，只保留：
   - `p`
   - `t`
   - `start_progress` 会被转换为秒格式的 `t`
6. 返回 `302`，并附带 `Cache-Control: no-store`。

## 返回规则

- 空路径：`400 Missing path`
- 上游没有 `Location`：`502 Upstream missing Location`
- 上游 `Location` 非法：`502 Invalid Location URL`
- 跳转域名不在白名单内：`502 Forbidden redirect host`

## 本地开发

依赖：

- Rust
- `wrangler`

安装依赖后可直接运行：

```bash
npx wrangler dev
```

默认构建命令定义在 [wrangler.toml](/Volumes/workspace/rustproj/workers/b23/wrangler.toml:1)，会调用：

```bash
cargo install -q "worker-build@^0.8" && worker-build --release
```

## 部署

```bash
npx wrangler deploy
```

## 测试

运行单元测试：

```bash
cargo test
```

测试文件在 [src/tests.rs](/Volumes/workspace/rustproj/workers/b23/src/tests.rs:1)，覆盖了：

- path 归一化
- 上游 URL 构造
- `Location` 域名白名单校验
- query 参数清洗
- `start_progress` 到 `t` 的转换
- 非法 URL 处理

## 项目文件

- [src/lib.rs](/Volumes/workspace/rustproj/workers/b23/src/lib.rs:1)：Rust Worker 主实现
- [src/tests.rs](/Volumes/workspace/rustproj/workers/b23/src/tests.rs:1)：单元测试
- [worker.js](/Volumes/workspace/rustproj/workers/b23/worker.js:1)：原始 JavaScript 参考实现
- [wrangler.toml](/Volumes/workspace/rustproj/workers/b23/wrangler.toml:1)：Cloudflare Worker 配置
