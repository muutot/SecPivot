# KeePass Options ↔ SecPivot Settings Gap Analysis

HotKeyEntryMenu 已接入 `keyboard.entryMenuGlobal`（默认空）和快捷键页录制。
原生菜单覆盖所有已打开数据库的递归分组/条目，三项动作为 Auto-Type、
Copy User Name、Copy Password。数据库具名子菜单与根直属条目为本端增强；
回收站仍展示，Auto-Type 继承禁用仍生效。整批前端798项、原生1233项与ACL2项，
新焦点10/发布7项及既有依赖专项通过；类型/合同/构建/Clippy与最终格式覆盖。
浅色中文、深色英文、自定义实际颜色与桌面/320px录制/移除/Esc取消通过。
原生编译、重复卡片与测试路径失败记录保留，受影响/剩余检查按字节复用续跑。
实际原生弹出/焦点/剪贴板/按键互操作待验，不能据设置卡片关闭平台 TODO。

Auto-Type 输入安全四项已映射 `integration.autoTypeSafety`，官方 false/空默认。
整批前端806项、原生1258项与ACL2项、窗口8/回放14项及依赖专项通过，
按源字节复用及受影响/剩余检查续跑；设置三主题/桌面/320px实际预览通过。
窗口/标题变化与禁止窗口规则在 Unicode 字符间检查并保持取消；未允许的
并发请求直接拒绝，准备前准入沿用到输入，来源关闭/改动与已有取消不能被
新回放重置。禁止窗口规则先全量原生校验再保存，支持精确/通配/有界 Rust
正则，非完整 .NET 正则。原100ms域名墙钟失败及Clippy失败记录保留；
最大批量输出、入队过期与真实QuickJS中断/同worker恢复分开验证，生产
100ms政策不变，原超时原因未确定，不证明负载可用性或一次全套通过。
TCATO 的已发布消息不能撤销；真实焦点/输入/WebView/其他平台证据仍缺失。

窗口打开/启动两项也已接入：`general.minimizeAfterOpeningDatabase` 等待主密钥和
KDF 提示完成后，以短期活跃来源票据控制最小化；`startMinimizedAndLocked`
下次原生启动保持空库并最小化，按既有偏好使用托盘，不读取保存主凭据。
均默认关闭。五项合批前端818项、原生1260项及ACL2项、窗口/启动11项和
凭据/回放专项、类型/合同/构建/Clippy/最终格式检查已覆盖；七组依赖专项
按输入源码与锁字节一致复用。前端两个适配失败和既有 URI Oracle 全跑失败
保留，分别只重跑受影响12项和原样隔离1项；原 URI 失败原因未确定，
生产100ms不变，不声称一次全套通过或负载可用性。真实启动/托盘仍待验证。

快速搜索焦点三项映射到 `general.focusResultsAfterQuickFind`、
`focusQuickFindOnRestore`、`focusQuickFindOnUntray`，官方默认均关闭。
输入过程中保留搜索光标，Enter 后可聚焦当前虚拟结果；实际恢复/托盘显示
由原生转换生成短期来源票据，旧会话及活动弹窗/编辑不得抢焦点。
本批统一组合验证已覆盖32种配置组合、原生重载与票据/旧来源拒绝；18组
中文浅色/英文深色/自定义、1280/320px实际设置/工具栏/表格预览通过，包含
Space开关、已选虚拟行/过滤首行/空列表焦点、输入/修饰Enter/IME光标保留。
真实 Windows/WebView/窗口恢复/托盘证据仍待补充。

> 本文只覆盖 Options 对话框可见项。KeePass `KeePass.config.xml` 的完整配置面（源码级穷举，字段过百）见 [KEEPASS-CONFIG-INVENTORY.md](KEEPASS-CONFIG-INVENTORY.md)。

证据来源：KeePass 2.57 官方手册镜像 [keepass.cool 2.57](https://keepass.cool/2.x/2.57/Lapersonnalisation.html)、[keepass.info search 帮助](https://keepass.info/help/base/search.html#mode_se)、官方 changelog 转载（[2.39 Large Entries](https://www.neowin.net/news/keepass-password-safe-2391/#1)、[2.53 报告对话框筛选框](https://www.3dfxzone.it/files/?object=html&objid=21228)）、开源镜像 [dlech/KeePass2.x](https://github.com/dlech/KeePass2.x)。外部资料只作导航，最终以 SecPivot 本地源码为准。

已对齐 `UI.RepeatPasswordOnlyWhenHidden`（Interface → Advanced，默认开）：Security 页设置同时控制本地/远程建库和修改主密钥。显示密码时清空并禁用重复栏，切回隐藏时同步一次；关闭选项后无论显隐都需要重复校验。依据官方 [AceUI.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePass/App/Configuration/AceUI.cs)、[PwInputControlGroup.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePass/UI/PwInputControlGroup.cs) 与 [KeyCreationForm.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePass/Forms/KeyCreationForm.cs)。前端真实提交函数/设置重载、原生 ConfigStore 旧配置/双值重载和实际浅色/深色/320px 渲染覆盖此项；密码不进入配置，原有凭据 IPC 不变。

## KeePass Options 六个 tab 与 SecPivot 现状

Auto-Type 匹配七项已映射为 `integration.autoTypeMatching` 并接入 Integrations
页、配置重载、全局快捷键与 TCATO：标题默认开，完整网址/主机/继承标签默认关，
破折号规范化默认开，过期候选/总是选择默认关。显式窗口关联独立参与候选，
普通文字精确匹配、`*` 通配与有界正则、官方七种破折号及 Windows ordinal
比较已实现；主机提取保留官方容错与 HTTP(S) www 规则。强制选择包括零候选，
事件显式携带来源会话；选择时重新读取设置并校验当前条目，消费一次待处理窗口后
才准备凭据。8组原生及官方54窗口/11主机对照通过；完整 SprEngine 字段编译、
.NET 专用正则、非 Windows Unicode、真实按键/WebView/客户端/Android 待验。
既有排序/8候选上限及搜索/回收站/浏览器策略保留为本端规则。

统一验证采用分阶段记录：782项前端及全部依赖专项通过；原生全跑1205项通过，
三项旧默认夹具修正和既有100ms worker原样重跑后，相关47+1+1项及ACL2项通过。
Clippy、最终构建/类型/契约/36项前端/格式通过，失败日志全部保留。实际组件
浅色/深色/自定义与桌面/320px、键盘切换和空候选关闭通过；这是合成预览。

`Defaults.Duplication` 三项偏好已接入 Database 页和复制确认弹窗，默认
ExtendTitle=true/CreateFieldReferences=false/CopyHistory=true。单条/批量菜单与
Ctrl+D 共用原生完整复制，保留历史/附件/图标/自动填充/原生元数据，修改当前
UUID/创建/访问/位置时间，引用仍指向原记录；新标题/凭据引用遵循库保护配置。
严格刷新偏好与来源/epoch 守卫防止切库误写，失败候选回滚；取消不改偏好。
凭据完整 U/P UUID 引用按需解析，循环/缺失/回收来源拒绝，终值不解释命令。
独立官方库84项、原生/前端/依赖专项和真实组件桌面/320px预览通过；保留
Ctrl+K 搜索为本端选择，通用嵌入引用编译、真实 WebView/客户端/Android 不由
这些合成检查关闭。浏览器 DTO 不完整，明确不支持复制操作。

常规页的自动加载外部数据库变化是 SecPivot 增强功能；官方配置目录源码
没有 `AutoReloadChangedFiles` 字段，不声称其为官方 Options 选项。独立开关
默认关闭，获得焦点/切换当前库及可见时每30秒读取加密字节；变更以两阶段
候选/一次性 token 应用，未保存编辑只在内存中合并，冲突时保留当前库。
弹窗、内联编辑/备注草稿和拖动暂缓检查；短暂应用禁用主界面，更新 epoch
后重建详情缓存。自动重载不写文件、上传或更新镜像。真实临时 KDBX、离线
MemoryStorage、配置重载、实际 controller/service/活动回归和浅色/深色/320px
预览通过；真实 WebView/provider/其他 OS/Android 和客户端互操作仍待验证。

`AceLogging.Enabled` 默认 false。官方 AppLogEx.Open 的常规构建文件写入被注释，
SecPivot 实现实际日志作为增强：常规页开关与原生启动/set_config 同步，在应用
数据目录 Logs 创建独占新文件。现有原生 eprintln 受统一门禁，动态格式参数
不求值为文本，日志只含 UTC、脱敏操作模板和类型限定的配置错误类别/位置。
关闭不建目录，不向 stderr 旁路输出；每文件1MiB上限，旧日志不覆盖/删除。
实际路径/可写状态/限额通过只读 IPC 反馈，开启的设置卡每5秒更新状态。
合成文件、真实宏、配置两模式子进程和实际设置/刷新函数已验证；隔离预览
覆盖中文浅色/英文深色、桌面/320px、开关/路径与失败/限额反馈，无横向溢出。真实
WebView/启动、Android 与第三方/框架日志不据此关闭。

`AceSecurity.KeyTransformWeakWarning` 默认 true，Security 页开关在 TS/Rust
持久化。数据库设置保存偏弱 KDF 成本、更换弱参数库主密钥前，使用共享取消/
继续提示；当前建库默认值已达标。按官方
[AesKdf.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePassLib/Cryptography/KeyDerivation/AesKdf.cs)
的 600000 轮与
[Argon2Kdf.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePassLib/Cryptography/KeyDerivation/Argon2Kdf.cs)
的 iterations × memory < 2 × 64 MiB 判断，不以算法名称或浮点截断代替。
确认绑定具体成本并在写入前消费，取消不丢草稿；改主密钥预检和提示绑定原会话/
视图代次。ConfigStore 旧配置/双值重载、实际提交函数与服务回归、独立提示组件
渲染覆盖该单元；真实 WebView/provider 仍待验证。

打开库的升级流程按官方
[KeyUtil.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePass/Util/KeyUtil.cs)
与 [MainForm_Functions.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePass/Forms/MainForm_Functions.cs)
接入：展示当前/推荐成本，同意后保留算法并应用 SecPivot 建库默认成本
（AES600000；Argon2/Argon2id3 ×64 MiB、4 lanes、v1.3，比官方告警门槛更高）。
与官方 UpdateUIState(true) 一样只产生未保存状态，普通保存才写入文件/远程；
原生寿命与参数校验、只读及保存串行化防止旧提示/旧保存覆盖新会话或成本。
提示按解密寿命只展示一次，返回标签页不会重复。临时 KDBX 保存/重开、离线
MemoryStorage、旧保存/停放会话及实际前端 controller/host/service 回归已覆盖；
真实 WebView/provider 与官方客户端互操作继续保留为待验。

`AceCloseDb.AutoSave` 已实现原生保存流程与 Security 页开关（默认 false）。
官方 [AceApplication.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePass/App/Configuration/AceApplication.cs)
定义该默认值；[MainForm_Functions.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePass/Forms/MainForm_Functions.cs)
的 CloseDocument 在关闭/锁定/退出前保存或询问，取消/保存失败则中止。
SecPivot 在多库关闭中额外验证整个会话集合及并发修改，失败时保持所有会话打开；
先前成功的保存仍然有效。原生临时 KDBX、离线 remote、配置重载、实际前端服务和
设置浅色/深色/320px 渲染已有证据；真实 WebView 关窗/托盘及 Android 运行验证未关闭。

### Security（安全）

密钥文件搜索按官方 KeyPromptForm 的异步候选流程接入：驱动器根目录 .key/.keyx，
不递归、不读内容、不自动选择；默认开，移动盘默认关。两项配置镜像官方
AceIntegration，安全页设置控制本地/最近/远程打开及锁屏候选列表。主搜索关闭时
忽略移动盘标志；输入框仍可手动浏览。Windows 原生扫描增加5秒响应、单 worker
与目录/候选限额；慢盘超时后 worker 仍持许可，防止重复提示堆积读取。
合成目录、慢任务、配置重载及实际 controller/host 验证已覆盖；未搜索用户
实际驱动器，真实 WebView/移动盘与其他平台候选发现继续待验。

主密钥过期所需的 KDBX `MasterKeyChanged` 时间已修复：本地/远程建库
初始化 UTC 秒级时间，更换主密钥成功后将实际写入的时间回填会话；并发编辑
继续保留，普通保存/另存为/改 KDF 不更新主密钥年龄。临时 KDBX 与离线
MemoryStorage 回归覆盖保存重开、仅密钥文件和失败路径。
`MasterKeyChangeForceOnce` 的未设置/False/True 已在依赖模型和 XML 转换中
保留，实际 KDBX/离线远程保存、另存为、改 KDF 与只读回归通过。
成功更换主密钥时，同次权威保存将 True 消费为 False，再回填会话；失败/
只读拒绝保留原请求。真实 KDBX、仅密钥文件、并发及离线远程回归通过。
全局 `MasterKeyExpiryRec` / `MasterKeyExpiryForce` 字符串默认禁用并在 TS/
原生配置中保留。原生只读评估已接入数据库天数与全局 XML 时长/日期截止规则，
强制优先；无效规则单独反馈，有效规则继续判断。真实临时 KDBX/离线 remote、
.NET Framework `XmlConvert` 独立参考值及实际前端配置/会话守卫回归通过。
安全页现有两个规则卡，草稿经实际原生解析器校验后显式应用，下次打开生效。
打开时先处理主密钥到期，再处理弱 KDF；建议允许稍后，强制仅允许更换或
关闭，返回/取消/失败均不放行。只读禁用更换，关闭失败保留提醒；表单共用
重复密码/弱参数确认，原生可选寿命 token 在准备改密钥前拒绝旧会话。
实际 controller/host/form/service、原生寿命与浅色/深色/320px 渲染已验证。
这是官方式打开提示策略，并非所有原生密钥 API 的全局访问禁令。
原生 WebView/provider/官方客户端运行仍待，不能标记整个条目完成。

`AceSecurity.MasterKeyTries` 按官方
[AceSecurity.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePass/App/Configuration/AceSecurity.cs)
与 [MainForm_Functions.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePass/Forms/MainForm_Functions.cs)
的打开提示循环接入：默认 3，正 int32 范围，每个新打开意图重新计次。
本地/最近/远程打开与锁屏手动/Hello 解锁均在提交前预留一次，提交失败
（含 I/O）计次，Hello 取凭据失败不计次；耗尽后清空字段并结束本次提示。
新提示与组件销毁使旧回调失效，重复提交不另占次数。配置与计次不保存凭据，
不增加原生 IPC 限流或永久锁库，也不构成离线防破解。
实际生产提交函数的合成边界回归与 ConfigStore 旧配置/范围/重载测试覆盖此项；
共享设置卡浅色/深色/320px 渲染为外观证据，真实 WebView/provider 仍待验。

| KeePass 项                                | SecPivot 状态                                                                                                  | 证据                                          |
| ----------------------------------------- | -------------------------------------------------------------------------------------------------------------- | --------------------------------------------- |
| Lock workspace after inactivity (seconds) | ✅ `security.autoLockMinutes`                                                                                  | SecuritySettingsPanel SettingRangeCard        |
| Lock after **global user inactivity**     | ❌ 未实现（需要系统级空闲检测，WebView 内不可靠）                                                              | —                                             |
| Clipboard auto-clear time                 | ✅ `security.clipboardClearSeconds`                                                                            | security.ts copyText                          |
| By default, new entries expire in N days  | ✅ **`security.defaultExpireDays`**（本轮 510416c 新增）                                                       | EntryEditorDialog create mode 预填            |
| Lock when minimizing to tray              | ✅ `security.lockOnMinimizeToTray`（本批实现）：隐藏到托盘时复用 `tray-lock` 事件锁定；需先启用 minimizeToTray | src-tauri/src/lib.rs handle_close_requested   |
| Lock when minimizing to taskbar           | ⚠️ `lockOnFocusLoss` 靠 window blur 覆盖                                                                       | security.ts installFocusLock                  |
| Lock on workstation lock / user switch    | ⚠️ blur 通常伴随，非显式事件                                                                                   | —                                             |
| Lock on suspend / remote-control change   | ❌ 需原生系统事件                                                                                              | —                                             |
| Exit instead of lock / Always exit        | ❌ 未实现                                                                                                      | handle_close_requested 恒为退出/托盘          |
| Secure desktop for master key             | ❌ 未实现（Windows 安全桌面，成本高）                                                                          | —                                             |
| Master key tries                          | ⚠️ `security.masterKeyTries`（默认 3）：每次打开提示预算；真实 WebView/provider 待验                           | MasterKeyAttempts / VaultWelcome / LockScreen |
| Warn on weak key transformation           | ⚠️ `security.keyTransformWeakWarning`：改成本/主密钥及打开弱库升级提示；真实 WebView/provider 待验             | SecuritySettingsPanel / KdfUpgradePrompt      |

### Policy（策略）

KeePass 的 Policy tab 是**管理员强制策略**（最小密码长度、字符类、主密码最小质量/长度、过期强制、复制/导出权限等），面向企业部署。SecPivot 是个人本地优先客户端：

- ✅ 密码生成器已有 `length / includeUpper / includeLower / includeDigits / includeSymbols / excludeSimilar / excludeAmbiguous / customCharset / excludeChars / requiredChars / pattern` 与命名配置档（Database 页）。
- ✅ 数据库历史/回收站策略在 **Database Settings**（KeePass 官方也在 Database Settings → Advanced/Compression/Recycle Bin，不在 Options），已完整实现（`history_max_items` / `history_max_size` / `recyclebin_enabled`）。
- 回收站新建折叠偏好 `Defaults.RecycleBinCollapse` 对应应用 Database 页的 `database.recycleBinCollapse`，默认 false，仅影响新建/失效替换回收站；已有分组展开状态保留。删除菜单与 Delete/Shift+Delete 传递显式永久删除意图，混合选择明确显示永久/回收数量，回收站自身及其祖先使用永久确认。真实 WebView 与跨客户端操作仍待验证。
- ❌ 强制策略执行（enforce）无对应需求：强加会给现有库造成"改不了密码"的锁死风险。**建议不实现纯 UI 壳**。

### Interface (1) / (2)（界面）

`MainWindow.EscAction` 已映射为 `general.escapeAction`，默认 Lock；None、Lock、
Minimize、MinimizeToTray、Exit 与官方 AceMainWindow/ProcessCmdKey 对齐。
外观→窗口页使用共享 Select；主窗口只处理无修饰、非 IME/重复且未被控件
消费的 Esc。弹窗、菜单与内联草稿保留优先级，独立解锁输入保留凭据草稿。
锁定复用手动流程；显式桌面窗口命令拒绝非 main 窗口，退出请求 app.exit
后仍经过既有原生保存/放弃/取消门禁，独立于关闭按钮的托盘偏好。收起到
托盘要求实际图标并读取现有锁定设置，锁定事件发送失败恢复可见窗口。
旧配置/五值重载、生产 page/手动锁定与原生命令/托盘函数的合成边界回归
已通过；真实 WebView/托盘/退出生命周期及其他平台仍待验证。

`MainWindow.QuickFindExcludeExpired` 默认 false，已映射为
`general.quickFindExcludeExpired` 并接入外观→显示页和实际工具栏搜索。
非空快速搜索按当前到期时间排除，等于当前时间也排除；普通浏览及高级
搜索保留各自筛选。依据官方
[AceMainWindow.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePass/App/Configuration/AceMainWindow.cs)、
[MainForm_Functions.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePass/Forms/MainForm_Functions.cs)
及 [PwGroup.Search.cs](https://github.com/dlech/KeePass2.x/blob/VS2022/KeePassLib/PwGroup.Search.cs)。
旧配置/双值原生重载、实际编译 Svelte 筛选与 store、时间边界/偏移/继承/
替换/关闭及浅色/深色/320px预览已验证；真实 WebView/跨平台运行仍待。

| KeePass 项                                       | SecPivot 状态                                                                                                                               |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------- |
| UI language / theme                              | ✅ `general.language` / `theme`                                                                                                             |
| Minimize to tray                                 | ✅ `security.minimizeToTray`                                                                                                                |
| Show recent files / max count                    | ✅ `general.recentFiles`（上限 12，与 KeePass AceMru 默认值对齐）                                                                           |
| Always on top                                    | ✅ `general.alwaysOnTop`（本批实现）：Appearance → Window 开关，经 `set_always_on_top` Tauri 命令即时生效                                   |
| Escape key action (None/Lock/Minimize/Tray/Exit) | ⚠️ `general.escapeAction` 默认 Lock；五种操作、编辑/弹窗优先和原生退出保存门禁已接入，真实 WebView/平台待验                                 |
| Drop to background after copy                    | ⚠️ `general.dropToBackAfterClipboardCopy` 默认关；Windows 能力门禁、条目/OTP 复制及保存/锁定组合已接入，真实 Windows/WebView 与其他平台待验 |
| Confirm before cmd:// / {CMD:...} / {REF:P@...}  | ❌ 未实现（TCATO/URL 执行确认）                                                                                                             |
| Expiry soon days                                 | ✅ `security.expirySoonDays`（默认7天，开库提醒消费）                                                                                       |
| Toolbar / columns config                         | ✅ `toolbarItems` / `entryColumns`                                                                                                          |
| Show entries of subgroups (View menu)            | ⚠️ `general.showEntriesOfSubGroups`，默认关；直属/后代浏览、视图复选菜单和原生配置重载已接入，真实 WebView待验                              |
| Font sizes / density                             | ✅ `fontSizes` / `density`                                                                                                                  |
| Window effect / opacity                          | ✅ `windowEffect` / `windowOpacity`                                                                                                         |

### Integration（集成）

| KeePass 项                                        | SecPivot 状态                                                                                                                                                                                                                            |
| ------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Auto-Type window matching / selection             | ⚠️ `integration.autoTypeMatching` 七项与原生匹配/候选确认已接入，完整字段编译与真实平台待验                                                                                                                                              |
| Auto-Type global hotkey                           | ✅ `keyboard.autoTypeGlobal`                                                                                                                                                                                                             |
| Auto-Type password-only / selected global hotkeys | ⚠ 两个默认空绑定、原生模式/窗口/一次性请求与当前单选已接入；真实 OS/WebView/按键待验                                                                                                                                                     |
| Manual saved-sequence / password-only shortcuts   | ⚠ Ctrl+V 使用条目/分组序列，缺省保持不提交；仅密码应用绑定默认空，原生只读取密码；实际键入待验                                                                                                                                           |
| TCATO summon hotkey                               | ✅ `keyboard.tcatoSummonGlobal`（KeePass 双通道混淆对等）                                                                                                                                                                                |
| Browser integration                               | ✅ `bridge` (KeePassHttp) / `rpc` (KeePassRPC)                                                                                                                                                                                           |
| URL overrides                                     | ✅ `integration.urlOverrideEnabled` / `urlOverride`（单一全局模板）/ `builtInOverridesEnabled`（27 内置）/ `customOverrides`；桌面 `open_entry_url`：条目模板优先于启用的全局模板，展开后匹配一次内置/自定义协议规则；开关仅控制全局模板 |
| Auto-Type inter-key delay / abort-on-window       | ❌ 未实现（KeePass.config.xml-only 高级项）                                                                                                                                                                                              |

### Advanced（高级）

| KeePass 项                                                                        | SecPivot 状态                                                                                                                               |
| --------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Auto-save after modifying an entry（KeePass Options → Advanced → Start and Exit） | ✅ `security.autoSaveAfterEdit`（本批实现）：编辑/新增成功后走页面守卫的 `vault.save()`；失败保留脏状态                                     |
| Backup on save / count / template                                                 | ⚠️ 已实现独立本地开关、数量/模板及全部文件覆盖路径；加密旧文件/仅自有备份保留策略与设置回归通过，真实 WebView/其他 OS/Android provider 待验 |
| Auto-reload changed files                                                         | ⚠️ SecPivot 默认关闭增强，已接入两阶段重载；原生平台运行待验                                                                                |
| History retention                                                                 | ✅ 数据库级（Database Settings）                                                                                                            |
| Recycle bin                                                                       | ✅ 数据库级（Database Settings）                                                                                                            |
| Plugin / trigger system                                                           | ❌ 不适用                                                                                                                                   |

## 推荐落地顺序（可验证、不造壳）

1. ✅ **defaultExpireDays**（完成，510416c）
2. ✅ **Expiry soon days**：已有 `security.expirySoonDays`，`showExpiredOnOpen` 与 `notifyExpiredEntries` 提供真实消费点；旧的“无消费点”结论已撤销。
3. ✅ **Always on top**（完成，0b4a790）：`general.alwaysOnTop` 默认 false，Appearance → Window 开关，settings-bootstrap 经 `set_always_on_top` Tauri 命令即时应用。
4. ✅ **Auto-save after edit**（本批完成）：`security.autoSaveAfterEdit` 默认 false，编辑/新增成功后调用页面守卫的 `vault.save()`，失败保留脏状态可手动重试。
5. ✅ **Lock on minimize to tray**（本批完成）：`security.lockOnMinimizeToTray` 默认 false，隐藏到托盘时复用 `tray-lock` 事件锁定，UI 依赖 minimizeToTray 开关。
6. ⚠️ **Drop to background after copy**：默认关闭配置、外观窗口设置与条目/OTP 复制已接入。敏感复制先完成保存与锁定，取消/失败不退后台；代次、超时与会话守卫拒绝旧动作。Windows 原生调用为最佳努力，真实 WebView/共享剪贴板与其他平台仍待验证。
7. ✅ **URL overrides**：全局模板、内置/自定义协议规则与原生打开链路已接入。**Auto-Type inter-key delay** 已因当前 Windows 后端不支持列入不实现项，不再作为占位开关的待办。

不建议实现：Policy 强制策略（会把个人用户锁死）、Secure desktop（高风险高成本）、纯 UI 无行为的占位开关。
