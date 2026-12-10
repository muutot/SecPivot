# SecPivot Desktop v1.7.0

> 专业、紧凑、信息密度高的 KeePass 桌面客户端；本地库优先，远程存储由用户显式选择。
>
> Released: 2026-12-10

---

## 远程存储与数据迁移

- **保存到远程** — 新增「保存到远程…」流程：上传当前数据库到所选 S3/WebDAV 配置并切换会话目标；同名文件必须先确认覆盖，上传期间的编辑会保留为未保存状态 | [`45a8a691`](https://github.com/muutot/SecPivot/commit/45a8a691)
- **远程凭据失败说明** — 保存的凭据无法读取时给出明确原因，不再让用户面对无法诊断的失败 | [`6f0136e6`](https://github.com/muutot/SecPivot/commit/6f0136e6)
- **变更日志合并保留** — 双设备远程合并保留双方的变更批次，避免日志在同步后丢失 | [`96da925f`](https://github.com/muutot/SecPivot/commit/96da925f)

## 数据库变更日志

- **加密的纯名称变更日志** — 在 KDBX 内记录每次变更事务的对象类型、名称、动作和字段名；密码、笔记、附件内容及 OTP 种子不进入日志 | [`052170a6`](https://github.com/muutot/SecPivot/commit/052170a6)
- **可检索的变更视图** — 紧凑对话框提供过滤、按日分组、分页和定位到条目/分组 | [`052170a6`](https://github.com/muutot/SecPivot/commit/052170a6)

## 导入与交换

- **原子导入与图标处理** — 来源分组和条目一次性发布，减少中途失败留下的半成品状态 | [`391a7be7`](https://github.com/muutot/SecPivot/commit/391a7be7)
- **1Password 兼容增强** — 支持 1PIF 文件、站点身份、来源元数据与完整源记录；LastPass 支持安全笔记、CSV 解码选择、未映射列与旧版实体解码 | [`a889ff51`](https://github.com/muutot/SecPivot/commit/a889ff51) · [`ebd53646`](https://github.com/muutot/SecPivot/commit/ebd53646) · [`b7b67848`](https://github.com/muutot/SecPivot/commit/b7b67848)
- **剪贴板条目交换** — 统一单格式和多格式发布，支持完整 PlainXml 复制与粘贴，并把清理责任绑定到一次提交 | [`c109c561`](https://github.com/muutot/SecPivot/commit/c109c561) · [`52f00efa`](https://github.com/muutot/SecPivot/commit/52f00efa) · [`7785df66`](https://github.com/muutot/SecPivot/commit/7785df66)

## 自动填充与 URL 投影

- **URL 组件投影扩展** — 覆盖 WebSocket、mailto、显式 file、隐式 DOS/UNC、FTP 和 literal scheme，并修复转义路径分隔符与保留问号的行为 | [`184294de`](https://github.com/muutot/SecPivot/commit/184294de) · [`72a21d20`](https://github.com/muutot/SecPivot/commit/72a21d20) · [`7dd5658b`](https://github.com/muutot/SecPivot/commit/7dd5658b)
- **选择器字段引用与序列编辑** — 自动填充选择器显示列可编译字段引用；序列编辑器扩充特殊键、重复、延时、修饰键、自定义字段和变换向导 | [`99953cd5`](https://github.com/muutot/SecPivot/commit/99953cd5) · [`627a8743`](https://github.com/muutot/SecPivot/commit/627a8743)
- **分组自动填充属性** — 分组属性中可直接编辑默认序列，并展示继承的标签来源 | [`d5673597`](https://github.com/muutot/SecPivot/commit/d5673597) · [`9dc9ab97`](https://github.com/muutot/SecPivot/commit/9dc9ab97)

## 检索、报告与批量操作

- **密码分析报告** — 新增重复密码、密码质量、相似密码对/簇、元数据与过期范围检索，并把报告结果接入条目列表 | [`cf13140d`](https://github.com/muutot/SecPivot/commit/cf13140d) · [`97b9bb22`](https://github.com/muutot/SecPivot/commit/97b9bb22) · [`4fe2ac29`](https://github.com/muutot/SecPivot/commit/4fe2ac29)
- **历史与高级搜索** — 支持完整历史事件查看、历史快照检索、UTF-16 码元计数以及受限正则/被动文本转换 | [`2a9f127f`](https://github.com/muutot/SecPivot/commit/2a9f127f) · [`f081d09a`](https://github.com/muutot/SecPivot/commit/f081d09a)
- **批量条目与分组维护** — 支持移动条目到分组、按保存顺序重排、移至上一父级、分组排序、复制及递归展开 | [`4d0dda4c`](https://github.com/muutot/SecPivot/commit/4d0dda4c) · [`2a55cce5`](https://github.com/muutot/SecPivot/commit/2a55cce5) · [`2cb43e7c`](https://github.com/muutot/SecPivot/commit/2cb43e7c)

## 界面、字体与自定义图标

- **紧凑视图配置** — 可配置列、排序、工具栏可见性、详情面板位置和界面语言；窄屏、短窗与焦点 ownership 同步收敛 | [`729c2ff4`](https://github.com/muutot/SecPivot/commit/729c2ff4) · [`af7b4f59`](https://github.com/muutot/SecPivot/commit/af7b4f59) · [`41cc14ed`](https://github.com/muutot/SecPivot/commit/41cc14ed)
- **显示字体控制** — 支持本地字体名、小数磅值、下划线/删除线、附件字体与 installed font family 预览 | [`5273b72c`](https://github.com/muutot/SecPivot/commit/5273b72c) · [`aa00342f`](https://github.com/muutot/SecPivot/commit/aa00342f) · [`87963524`](https://github.com/muutot/SecPivot/commit/87963524)
- **图标兼容与编辑** — 支持有界 EMF/WMF 图标解码、普通 WMF 记录帧、自定义图标选择与批量编辑保留 | [`ce140001`](https://github.com/muutot/SecPivot/commit/ce140001) · [`51289999`](https://github.com/muutot/SecPivot/commit/51289999) · [`e56d56e7`](https://github.com/muutot/SecPivot/commit/e56d56e7)

## 隐私、安全与稳定性

- **剪贴板隐私设置** — 新增可配置的发布格式与查看器排除策略，退出和替换路径的 ownership 修复同步落地 | [`acac3430`](https://github.com/muutot/SecPivot/commit/acac3430) · [`30ae745c`](https://github.com/muutot/SecPivot/commit/30ae745c)
- **错误提示与平台构建** — 新版本 KDBX 提示明确说明未知内容会丢失；非 Windows 桌面也可编译托盘设置，修复 Linux CI 的 cfg 不匹配 | [`91cd8de7`](https://github.com/muutot/SecPivot/commit/91cd8de7) · [`e44b21ac`](https://github.com/muutot/SecPivot/commit/e44b21ac)
- **源码级秘密审计** — 记录 renderer、本地日志与密钥文件读取路径的秘密处理边界 | [`9946c87e`](https://github.com/muutot/SecPivot/commit/9946c87e)

## 构建产物

- **NSIS 安装包**: `SecPivot_1.7.0_x64-setup.exe`
- **便携版 ZIP**: `SecPivot-1.7.0-portable.zip`
- **Android APK**: `SecPivot-1.7.0-android-arm64-v8a.apk`、`SecPivot-1.7.0-android-x86_64.apk`
- **校验和**: `SHA256SUMS-windows.txt`、`SHA256SUMS-android.txt`

发布工作流会校验标签提交与三处版本一致，并仅在 Windows 验证与极限优化构建、Android 构建与签名全部成功后生成草稿发布。当前版本包含大量平台相关改动；已完成本地完整验证与合成夹具检查，真机、真实客户端和发布产物仍按项目验收清单逐项确认。
