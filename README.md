<img src="src/web/public/receipt.svg" width="68" alt="Receipt Master" />

# Receipt Master

自托管的家庭收据管理工具，支持 Web、Android 和 iOS。

- 拍照、上传多页收据，或手动录入。
- 自动识别商品、单价、折扣、押金和税费，金额对不上时再复核一次。
- 按店铺、商品和分类查看消费趋势，保留原始照片。
- 家庭成员各自登录，收据与照片按账户隔离。

[下载 Android APK](https://github.com/yzard/receipt_master/releases/latest) · [部署指南](docs/nas_deployment.md) · [OCR 配置](docs/shared_inference.md)

## 界面

以下为同一组虚构家庭消费记录。点击图片可查看原图。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/web-dark.png">
  <img src="docs/screenshots/web-light.png" alt="网页版收据列表和侧栏">
</picture>

<p align="center">
  <img src="docs/screenshots/ios-light.png" width="32%" alt="iPhone 浅色模式">
  &nbsp;&nbsp;
  <img src="docs/screenshots/ios-dark.png" width="32%" alt="iPhone 深色模式">
</p>

[网页版浅色](docs/screenshots/web-light.png) · [网页版深色](docs/screenshots/web-dark.png)

## 快速开始

- 安装 Docker、Compose 和 Buildx，在项目根目录运行 `python3 docker/prepare_playground_config.py --root .` 生成配置。
- 在 `playground/backend_api/config.toml` 填入兼容 OpenAI 的视觉模型地址、模型名和 API key，详见 [共享推理](docs/shared_inference.md)。
- 运行 `./run_playground.sh`，打开终端显示的地址。首次登录使用 `admin` / `admin`，按提示修改密码。在手机登录页填写自己的服务地址。
- 数据保存在挂载的 `/data` 中。迁移前请备份数据库、照片和配置。

## 构建与发布

- 正式 APK 通过 GitHub 发布。推送到 `main`（纯文档和许可证更新除外）或在该分支手动运行时，[Actions](.github/workflows/release-apk.yml) 会运行测试，构建并发布签名 APK 和 SHA-256 校验文件。
- Android 手机通常选 `arm64`，兼容的模拟器选 `x86_64`。自行构建和 GitHub 发布版的签名可能不同。
- Fork 后需在仅允许 `main` 的 `android-release` 环境中配置 Actions 密钥 `RECEIPT_ANDROID_KEYSTORE`（Base64 编码的原签名文件）和 `RECEIPT_ANDROID_KEYSTORE_PASSWORD`。发布时校验包名、版本码、V2/V3 签名及原证书指纹。Fork 独立发行需在 `docker/android_release.py` 中配置自己的证书指纹，可用仓库变量 `RECEIPT_BACKEND_ENDPOINT` 指定默认服务地址。
- `./build_docker.sh` 构建包含 Web 和 APK 的 API 镜像。[iOS 构建](docs/ios_validation.md) 需要 macOS、Xcode 和 Flutter。
