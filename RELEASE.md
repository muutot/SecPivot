# SecPivot Desktop v1.8.0

> 专业、紧凑、信息密度高的 KeePass 桌面客户端；本地库优先，远程存储由用户显式选择。
>
> Released: 2026-12-20

---

## 设置与代理

- **KeePass 对齐的代理配置** — 完整对齐代理类型、地址/端口与认证规则，凭据使用受保护存储，并接入远程存储、站点图标与 HIBP 等 HTTP 客户端 | [`65416b05`](https://github.com/muutot/SecPivot/commit/65416b05)
- **设置分组与导航精简** — 统一按语义分组设置卡片与工具栏动作，兼容旧版工具栏默认值的单次迁移，并保留显式分隔线 | [`82c50f24`](https://github.com/muutot/SecPivot/commit/82c50f24) · [`f3e5d350`](https://github.com/muutot/SecPivot/commit/f3e5d350)
- **紧凑设置与字体控件** — 收紧紧凑布局下的共享设置、字体与过期规则控件，同时保持键盘焦点顺序与窄屏操作可用性 | [`5d2c6f5b`](https://github.com/muutot/SecPivot/commit/5d2c6f5b) · [`d2540209`](https://github.com/muutot/SecPivot/commit/d2540209) · [`a04d8c05`](https://github.com/muutot/SecPivot/commit/a04d8c05)

## 远程存储与检索

- **上传前选择配置与目录** — 保存到远程时先选择目标配置和已有目录，再输入文件名，保留同名覆盖确认与上传期间编辑未保存语义 | [`4dfe5405`](https://github.com/muutot/SecPivot/commit/4dfe5405)
- **全局搜索快捷键** — `Ctrl+Shift+F` 清除当前分组与报告过滤并聚焦条目搜索框 | [`c2a6b0ac`](https://github.com/muutot/SecPivot/commit/c2a6b0ac)

## 数据库、安全与平台

- **未知 KDBX XML 元素保留** — 加载和再次保存时保留未建模的 XML 子树，包括属性、命名空间、嵌套元素与 CDATA，并在移动、复制、历史变更与合并中维持归属 | [`e68046e7`](https://github.com/muutot/SecPivot/commit/e68046e7) · [`8fff8118`](https://github.com/muutot/SecPivot/commit/8fff8118)
- **Android 后台原生锁定** — Android `onPause` 时由原生层保存并关闭全部数据库，避开 SAF 选择器内部暂停，恢复后通知 renderer 重新核对会话 | [`56fbb4f8`](https://github.com/muutot/SecPivot/commit/56fbb4f8) · [`f8bf2b3a`](https://github.com/muutot/SecPivot/commit/f8bf2b3a)
- **Unix 卷根密钥文件发现** — 将密钥文件建议扩展到已挂载卷根目录，保留显式选择、不读取密钥内容与可移动/外置卷开关 | [`46037520`](https://github.com/muutot/SecPivot/commit/46037520) · [`e2466191`](https://github.com/muutot/SecPivot/commit/e2466191)

## 自定义图标兼容

- **经典 EMF/WMF 子集扩展** — 继续接纳 mapper/stretch/miter 状态、播放中性 escape 与调色板校正记录，以及 `EMR_EXTTEXTOUTA/W`/`EMR_POLYTEXTOUTA/W` 的任意不重叠字符串与步进数组布局 | [`21498948`](https://github.com/muutot/SecPivot/commit/21498948) · [`af5ba9aa`](https://github.com/muutot/SecPivot/commit/af5ba9aa) · [`48e5192c`](https://github.com/muutot/SecPivot/commit/48e5192c)
- **图标测试与选择器改进** — 合并 metafile 测试辅助代码；自定义图标管理器与共享选择器采用响应式布局、网格漫游焦点并去除重复内置字形 | [`3b65f1fb`](https://github.com/muutot/SecPivot/commit/3b65f1fb) · [`86bce236`](https://github.com/muutot/SecPivot/commit/86bce236) · [`d6e4dad4`](https://github.com/muutot/SecPivot/commit/d6e4dad4) · [`5b697f70`](https://github.com/muutot/SecPivot/commit/5b697f70)
- **移动端多图标导出** — 移动端多选导出打包为单个 `application/zip` 文档，先在内存中完成后再一次写入，失败不产生部分结果 | [`a301c063`](https://github.com/muutot/SecPivot/commit/a301c063)

## Auto-Type 与 URL 投影

- **System.Uri 对齐修复** — WS(S) 路径转义与点段压缩、显式 file URL 空 authority 盘符校验、IPv6 主机八组大写十六进制表示，以及 HTTP/FTP 编码点段和尾随点处理均与 `System.Uri` 对齐 | [`9f3130a1`](https://github.com/muutot/SecPivot/commit/9f3130a1) · [`59d219b1`](https://github.com/muutot/SecPivot/commit/59d219b1) · [`bd42e0bb`](https://github.com/muutot/SecPivot/commit/bd42e0bb) · [`e90aaab0`](https://github.com/muutot/SecPivot/commit/e90aaab0)

## 编辑器与界面细节

- **条目编辑器紧凑排版修正** — 调整紧凑顶部内边距、标签页居中与水平间距，避免标签被滚动容器裁切 | [`75fdbd3b`](https://github.com/muutot/SecPivot/commit/75fdbd3b) · [`6e79e232`](https://github.com/muutot/SecPivot/commit/6e79e232) · [`d20d2354`](https://github.com/muutot/SecPivot/commit/d20d2354) · [`a21a57b8`](https://github.com/muutot/SecPivot/commit/a21a57b8)
- **紧凑图标槽与按钮对齐** — 紧凑模式图标槽位限制在九列内，并校正图标库按钮与网格对齐 | [`7e8b89d8`](https://github.com/muutot/SecPivot/commit/7e8b89d8) · [`c7bfc634`](https://github.com/muutot/SecPivot/commit/c7bfc634)

## 构建产物

- **NSIS 安装包**: `SecPivot_1.8.0_x64-setup.exe`
- **便携版 ZIP**: `SecPivot-1.8.0-portable.zip`
- **Android APK**: `SecPivot-1.8.0-android-arm64-v8a.apk`、`SecPivot-1.8.0-android-x86_64.apk`
- **校验和**: `SHA256SUMS-windows.txt`、`SHA256SUMS-android.txt`

发布工作流会校验标签提交与三处版本一致，并仅在 Windows 验证与极限优化构建、Android 构建与签名全部成功后生成草稿发布。当前版本包含大量平台相关改动；已完成本地完整验证与合成夹具检查，真机、真实客户端和发布产物仍按项目验收清单逐项确认。
