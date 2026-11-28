# SecPivot 未完成项 / 待决策项

> 本文件只记录**尚未完成**或**尚未决策**的工作。已交付项不在此列。
> 状态：`[ ]` 待做 · `[~]` 部分完成，剩余部分明确 · `[?]` 待 Muu 决策。
> KeePass 官方设置全量对照见 `docs/KEEPASS-CONFIG-INVENTORY.md` 与 `docs/KEEPASS-OPTIONS-GAP.md`；本文件只收尚未关闭的条目。

## 一、明确待实现

- [~] 复制后退后台（`MainWindow.DropToBackAfterClipboardCopy`，官方默认关）：默认关闭的 TS/Rust 配置、重载、Windows 能力门禁与外观窗口设置已接入。条目字段、整条目文本和验证码复制成功后消费一次非秘密票据；敏感复制先完成保存/放弃与锁定，取消/保存失败不退后台，锁定后最小化仍按原设置执行。剪贴板代次/超时/清空、原生寿命/修订及 A→B→A 守卫拒绝旧动作；关闭事务在捕获与最终清理前同锁检查来源。原生窗口遍历仍有 512 步/循环检测及最终前台/目标校验，不强制焦点或最小化。专项回归及浅色/深色/自定义/320px 设置页面检查已覆盖；真实 Windows/WebView/共享剪贴板与其他平台尚未验证

- [~] 主密码过期提醒/强制（`MasterKeyExpiryRec` / `MasterKeyExpiryForce`）：日期/一次性标志保真及成功改密钥同次消费已交付；全局字符串默认禁用、配置重载、数据库天数/全局 XML 时长与日期截止规则、强制优先及无效规则反馈已接入原生评估/草稿校验 IPC。安全页显式应用规则，打开时先处理主密钥再处理 KDF；建议可稍后，强制只能更换或关闭，只读禁用更换，取消/失败不放行，旧会话回调与原生寿命校验已覆盖。真实临时 KDBX/离线 remote、.NET Framework 独立对照、实际 controller/host/form/service 回归及浅色/深色/320px 渲染通过；这是打开提示策略，非所有原生密钥 API 禁令。真实 WebView/provider 与官方客户端互操作仍待验证
- [~] 自动搜索密钥文件（`SearchKeyFiles` / `SearchKeyFilesOnRemovableMedia`）：默认开/移动盘默认关与旧配置重载已接入；Windows 原生根目录搜索 .key/.keyx，只列候选不读内容、不递归、不自动选择/提交。安全页开关、本地/最近/远程打开与锁屏已接入；5 秒响应、单 worker、4096 项/根目录与 128 候选限额，错误/超时可继续浏览。合成目录/慢 worker、配置与实际 host/controller 回归、浅色/深色/320px 鼠标/键盘选择与菜单退出已覆盖；共享 Select 弹出层修复模糊滚动容器裁剪。真实驱动器/WebView、其他平台发现与 Android provider 待验证
- [~] 本地保存备份：独立默认关闭的开关、保留 1–50 份及文件名模板已接入 TS/Rust 配置与数据库设置页；普通保存、另存为、改主密钥、关闭自动保存和新建覆盖均在写入前保留原加密文件。备份失败中止覆盖，成功写入后只清理本功能登记的旧备份；清理失败提示但仍认定保存成功。临时 KDBX/文件、配置重载、捕获任务/多会话、凭据清理及实际 Apply/store 和浅色/深色/320px 预览通过；更换主密钥前的备份仍使用旧密钥。真实 WebView、其他 OS 与 Android 文档 provider 未验证，URI 沿用现有保存路径
- [~] 自动重载外部变化（SecPivot 增强）：`general.autoReloadChangedFiles` 默认关闭，官方配置目录未找到同名字段，不映射虚构 `Ace*` 节点。获得焦点/切换当前库与可见时每30秒比较加密字节哈希；未变文件不解密，变更分两阶段准备/应用，干净库重载、未保存修改在内存合并，冲突/损坏/新密钥保留当前会话。弹窗、分组重命名、字段/备注编辑和拖动期间暂缓，应用时短暂禁用主界面；会话/修订/哈希与一次性10秒 token 防止旧候选覆盖，重载更新 renderer epoch 并清除旧详情缓存。临时 KDBX、离线 remote、原生 worker/保存门禁、实际 controller/service/内联活动回归和双主题/320px 合成预览通过；不写外部文件或镜像。真实 WebView/provider、其他 OS/Android 与官方客户端互操作仍待验证
- [~] 配置日志开关（`AceLogging.Enabled`）：默认关、旧配置重载、常规设置开关与原生启动/保存配置同步已接入；已有原生 eprintln 统一门禁，开启只写 UTC/脱敏模板与类型限定的配置类别/位置，不输出输入值或 stderr。独占新日志、不覆盖/删除旧文件，每文件 1 MiB 上限，实际路径/失败/限额反馈与状态轮询已接入；合成文件/宏及两模式配置子进程、实际设置/刷新回归已覆盖。真实 WebView/启动、Android 与框架/第三方日志口径仍待验证

## 二、部分完成（剩余边界明确）

- [~] Esc 操作（`MainWindow.EscAction`）：默认锁定，五种值的 TS/Rust 默认/严格规范化/重载、外观窗口页选择器与主窗口冒泡处理已接入。弹窗/菜单/内联编辑优先，重复/IME/修饰键、关闭/重载/繁忙及 TCATO 不触发；锁定复用既有保存/放弃/取消，最小化/托盘/退出走显式原生命令。托盘要求实际图标，实时读取锁定偏好，事件失败恢复窗口；退出保留 ExitRequested 保存门禁。生产 page/手动锁定函数及原生命令/托盘函数的合成边界回归、双主题/定制与桌面/320px 五组预览通过；真实 WebView/托盘/退出及跨平台运行仍待验

- [~] 显示子分组条目（`MainWindow.ShowEntriesOfSubGroups`）：默认关、TS/Rust 旧配置/双值重载、More → View 复选菜单与外观显示开关已接入。具体分组普通浏览仅直属/可选后代，全部条目与快速/高级搜索独立；隐藏选中项、详情焦点和范围锚点清理有实际编译的 page/filter/selection 回归。独立 KeePassLib2.59 直属/递归、空父组/虚拟结果对照和浅色/深色/定制、桌面/320px 五组鼠标/键盘预览通过。真实 WebView/跨平台运行仍待验

- [~] 快速搜索排除过期条目（`MainWindow.QuickFindExcludeExpired`）：默认关闭、TS/Rust 配置及双值重载、外观显示页开关与工具栏搜索已接入。只对非空快速搜索生效，普通浏览和高级搜索独立；按搜索时到期时间及官方 <= 边界判断，旧快照标志不覆盖有效时间。实际编译 Svelte 筛选/store、原生 ConfigStore、时间边界/偏移/继承/替换/关闭及双主题320px预览通过；真实 WebView/跨平台运行仍待验

- [~] 主密码重试次数（`AceSecurity.MasterKeyTries`）：默认 3 次、正 int32 配置及旧配置重载已接入；本地/最近/远程打开与锁屏手动/Hello 共用每次提示预算，耗尽后清空字段并结束本次提示，新打开意图重置。提交失败（含 I/O）计次，Hello 查询失败不计次；重复/过期提交有守卫。实际提交函数与 ConfigStore 回归已覆盖，真实 WebView/provider 仍待验；这是提示流程限制，不是永久锁库或离线防破解

- [~] Android TLS 信任链修复（SP-S125）：`webpki-root-certs` 1.0.10（移除 emSign ECC G3）与 `rustls-webpki` 0.103.16（拒绝不信任 SPKI）及最低安全版本约束已接入，其他锁依赖边保留。实际 Android builder 源码在 host 上的 async/blocking TLS、未知 CA 拒绝、八项不信任 SPKI 与根包回归通过；Android 目标编译仍缺 NDK clang，APK/真机/provider 待验

- [~] 弱 KDF 警告（`AceSecurity.KeyTransformWeakWarning`）：默认开启的配置、改 KDF/主密钥提醒已接入；打开旧库时展示当前/推荐成本，同意后按同一算法升级并保留未保存状态，普通保存才写入文件/远程。原生寿命/参数校验、只读、旧保存排队、多标签及临时 KDBX/离线 remote 与实际前端接线回归通过。真实 WebView/provider 与官方客户端互操作仍待验证

- [~] 关闭库时自动保存（`AceCloseDb.AutoSave`）：默认关闭的原生保存/放弃/取消流程已接入关闭标签页、锁定、关窗/托盘退出；临时 KDBX、离线 remote、并发会话及配置/前端回归通过。真实 WebView 关窗/托盘原生三按钮及 Android provider/后台运行仍待验证

- [~] 复制后锁定归属（SP-S11）：renderer 侧拓扑与视图代次有回归；原生多窗口 / OS ownership 尚未验证
- [~] 剪贴板并发生命周期（SP-11）：同 renderer 写入/条件清理/锁定清空已串行；跨窗口、原生二进制复制顺序、外部相同内容复制的 OS ownership 待验证
- [~] 条目历史版本：同秒历史仅到期设置不同的版本在当前时间相同/不同两条合并路径均保留，双向 KDBX 保存重开、逐版本恢复与重复合并回归通过；其他修改入口、其余同秒内容冲突与跨客户端完整语义仍待复核
- [~] 官方同步条目级合并：补齐当前时间不同路径的源历史保留与到期设置去重，避免依赖把同秒到期版本误当重复；其余同秒内容冲突与跨客户端边界待复核，不按标题字段回归认定完整历史/附件保真
- [~] 多数据库标签页拓扑：核心隔离与视图代次已实现并测试；拓扑操作与待处理切换交错、部分前端状态/清理路径仍需复核（子项已全部 `[x]`，最终整体复核未关闭）
- [~] 逐网址匹配策略：v2 文字前缀/有界 JavaScript 正则及 v1 兼容已交付；Bitwarden 原生导入补齐六模式，明确收集导出缺失的账户默认/等价域设置，并保留原始网址/顺序/nullable 元数据。来源 profile 采用官方固定 tldts 私有后缀/WHATWG 主机/Unicode 与等价域语义，原生历史/完整 XML/KDBX/Bridge/RPC 及编辑/模板保留已覆盖；61 个独立官方源码 Node 样例通过。来源设置弹窗及视图/修订代次守卫已接入；1Password 来源规则编码、真实客户端/WebView/Android provider 仍待实现或验证
- [~] 导入 Bitwarden JSON：原生有界读取/身份分组/collection 标签、八类型/日期/质量/收藏/OTP、受保护来源归档及一次发布/回滚已交付。逐 URI 六模式、显式账户默认/等价域选择及原始网址保留已接入原生来源 profile；设置不写应用偏好，非法形状/未知模式/大小越界整份拒绝，无效来源网址/正则按官方语义保留为不匹配行。全部官方登录/银行卡/身份链接 ID 已映射为受保护的本条目动态关联，支持缺失目标、名称碰撞、全名组合、编辑/模板保留和解除关联；源值修改在同次历史事务中更新别名，加载失败不冻结空值，同值解除/历史恢复、KDBX/完整 XML/条目交换、Bridge/RPC 与秘密缓存过期回归通过。双主题/320px 合成预览及配置的全部验证步骤通过；其他 KeePass 客户端保留存储值但不解释本端关联。来源原生完整历史/附件、真实客户端导出/WebView/Android provider 仍待实现或验证
- [~] 导入 1Password/LastPass：真实 1Password 导出运行验证缺失，完整兼容不标完成
- [~] 导入 1PUX：额外网址逐网址范围、复杂类型与源历史仍是 protected JSON；真实导出、原生选择器、Android provider / 新 APK 未验证
- [~] 导出 KeePass XML：原生已复用完整 KDBX 模型，保留空/同名/含分隔符的分组树、当前/历史字段和网站规则、附件引用/字节、元数据、图标及删除标记；日期转官方 UTC XML，空受保护值、CR 和非法内容/缺失附件/越界日期拒绝已覆盖，失败不覆盖目标或修改会话。明文确认明确包含附件与历史。独立编译官方 KeePassLib 2.59 已通过合成 XML 读取/对照/保存与原生 KDBX 重开，fixture/hash 已归档。官方重开会重置标准字段保护，重保存规范化未保护 CRLF，XML 不保留附件内存保护标志；完整外来元数据、浏览器导出、真实 GUI/WebView/Android provider 仍待验
- [~] 原生 XML 导入完整保真/原生互操作（SP-S30 之后）：菜单已改为原生路径/显示名选择，不传明文行或附件；有界 UTF-8/UTF-16 PlainXml 解析与稀疏/内联/压缩附件、完整分组/历史/图标、网站策略、日期和受保护空值接入。复制树采用新 UUID 并重映射内部引用，目标设置/密钥不替换，来源 XML 存受保护归档；一次发布且不自动保存，失败回滚，关闭/同 ID 重开拒绝旧任务。合成原生保存重开/失败门禁与实际前端入口/选择器代次通过；独立 KeePassLib 2.59 读取/对照/重保存与本端重开已通过，fixture/hash 已归档。官方标准字段保护/换行规范化、缺失日期默认值、既有 KDBX CustomData 类型解释与未知扩展身份语义仍有边界；真实 GUI/WebView/Android provider 待验
- [~] CI：工作流已覆盖 `npm run verify`；当前 HEAD 尚无远端运行证据
- [~] Release workflow：工作流已修正 NDK 工具、四 ABI universal APK、签名与产物硬门禁；当前 HEAD 远端运行及 APK 资产证据待补
- [~] KeePassHttp（Phase 1）：协议级测试通过；真机浏览器扩展验证不可行
- [~] KeePassRPC（Phase 2）：协议级自洽 + 手动 UI 验证；真机 Kee 扩展验证不可行
- [~] KeePassRPC 写路径（Phase 2b）：已交付；附加字段存 KDBX 字符串而非插件私有 KPRPC JSON 配置，更新覆盖字段但不清除陈旧自定义字段
- [~] 远程密码空白保真（SP-S75）：真实 provider、移动密钥存储、历史已被 trim 值的恢复不在此完成范围
- [~] WebDAV namespace/propstat/完整 XML 与真实 provider（SP-S71～S74）：DAV 命名空间/父级容器、完整属性文本、逐 propstat 状态与单文档根门禁已交付；失败属性不覆盖成功值或隐藏普通文件，响应级失败排除资源，缺失状态兼容，无效/重复状态整份拒绝。完整 XML1.0 语法校验覆盖忽略的扩展，补查代理字符引用/保留 PI 名称，不支持 DTD/XML1.1；31 个独立 .NET Framework XmlReader 样例一致。严格无替换解码保留 UTF-8、两种 UTF-16 和旧字符集文件名；原始/解码各 8MiB、事件/节点/深度/属性及10000对象上限已接入，声明长度与分块响应、语法拒绝和真实离线 PROPFIND 通过。29 项 WebDAV 和配置的全部验证步骤通过；未知 DAV 扩展业务语义、真实 provider/WebView/Android 仍待验证
- [~] 原生剪贴板写入（SP-S113）：未调用共享 OS 剪贴板，实际复制/客户端、外部相同内容代次、跨 renderer 顺序与手机 provider 未验证
- [~] 原生另存为（SP-S114/S115）：实际文件写入、手机选择器/provider、跨客户端行为不由合成测试关闭
- [~] 持久化状态回复排序（SP-S116）：真实 IPC 时序、手机 APK/选择器/provider 和其他平台不属于完成证明
- [~] 内部条目交换（SP-S87～S110 各自边界）：OS 剪贴板、KeePass 容器/保护方言/时间戳/历史、真实跨客户端交换、手机 provider、Android 新 APK 未验证
- [~] 原生 KDBX 日期异常处理（SP-S106）：损坏加密库实际 IPC/真机/provider 及完整日期互操作待验证
- [~] 临时主密码清理（SP-S107～S111）：框架/renderer/全进程内存擦除、keyfile read 内部缓冲、手机 provider 独立待审
- [~] 大字号窄屏选项显示（SP-S112）：Android 选择器、provider、任意配色对比度不据 browser 证据关闭
- [~] 空闲锁（SP-S68）：Android 原生 onPause/onStop 后台锁定、系统挂起、renderer 无法运行期间的后端定时约束未完成
- [~] 配置诊断（SP-S69）：移动端明文凭据存储、原生日志、Keystore/后台锁定验证未覆盖
- [~] 欢迎页仅密钥文件（SP-S67）：Android 选择器/持久授权、新 APK/真机 provider、真实云端流程未标记完成
- [~] 原生 KeePass 互操作：独立官方 KeePassLib 2.59 合成 XML 读取、KDBX 保存与本端重开已通过（见 XML fixture）；真实 KeePass GUI 客户端、完整对象/扩展语义与原生 WebView 尚未验证

## 三、待 Muu 决策

- [?] 推送重写后的本地 git 历史到 origin/main：当前本地已重写（audit 提交清理，272→161 + 后续提交），未推；`origin/main` 仍指旧历史，普通 pull 会分叉。备份 `B:\Software\AI\DSH\backups\secpivot-pre-rewrite-20261125.bundle`。此前决定"暂不推，只保留本地"
- [?] Policy 强制策略 / UIFlags / KeyCreationFlags / KeyPromptFlags：个人库强加会锁死用户；建议只做只读展示或完全不做，不造"改了也不生效"的 UI 壳
- [?] Secure desktop 主密钥输入 / ProtectProcessWithDacl：Windows 安全桌面成本高、官方自己不推荐；是否接受平台风险与维护成本
- [?] 通用插件系统 / 触发器系统：产品约束暂不接入；优秀插件能力仅在其安全边界、维护成本和产品价值明确时作为原生功能实现
- [?] Windows 收藏夹导出：架构不适用或价值不明确
- [?] 账户绑定（Hardware-bound, TPM）：此前用户暂缓
- [?] 原始 KeePass 原生事件规则（打开/保存/锁定/定时 → 备份/同步/筛选）：2026-08 已决定不做，若产品方向变化需重新确认
- [?] 密钥文件生成/纸质备份、Windows 用户账户密钥、YubiKey challenge-response：2026-08 已决定不做，若需支持要重新评估

## 四、明确不实现（仅存档，勿当待办）

以下为已决策的排除项，仅在此留痕，避免被误读为遗漏：

- 管理强制策略的实际 enforcement（个人库不适用）
- 打印系统、TAN 视图、插件缓存内部状态、Rect/DPI 等纯内部状态缓存
- `{CMD:...}` 占位符执行与确认、通用宏系统（安全与维护成本）
- Auto-Type 按键间隔（enigo 0.6 仅 Linux X11 支持，Windows 做即假开关）
- MinimizeAfterAutoType（当前最小化是焦点交接机制，改为可选有打错目标窗口风险）
- 全局空闲锁的 WebView 内检测（不可靠，需要系统级事件）
