<!-- Release-notes skeleton. Entries accumulate in ./Changelog.md as PRs land;
     before publishing a release, distill them:
     - user-visible changes only — no dev tooling, CI fixes, or refactors whose
       effect is already covered by another entry
     - describe outcomes, not internals: no internal module names, IPC or
       protocol details, or implementation mechanics — write what the user
       observes, not how the code achieves it
     - one line per theme: merge entries that share a root cause
     - each entry fits a single readable line (about 60 CJK characters); if it
       overflows, it is packing multiple themes or detail that belongs in the
       linked issue/PR — split it or drop the detail
     - line grammar: open with a verb (修复/新增/优化), with the platform
       first (Windows/macOS/Linux) when the change is platform-specific;
       merge sub-symptoms as 主题：症状、症状; full-width punctuation,
       「」 for UI labels, backticks for config keys and commands
     - platform entries sit under their platform heading (bold, emoji
       prefixed, ordered Windows/macOS/Linux, combined for pairs like
       macOS/Linux) at the end of their section;
       scripts-workflow/group_platforms.sh regroups, --check verifies
     HTML comments are stripped by the update dialog's sanitizer and hidden on
     GitHub, so they never reach users. -->
## v2.5.10

> [!IMPORTANT]
> 继2.4.6以来继续优化修复问题，是 bug 问题最少的版本；建议所有用户立即升级。
> 关于版本的说明：Clash Verge 版本号遵循 x.y.z：x 为重大架构变更，y 为功能新增，z 为 Bug 修复。

### 🐞 修复问题

- 修复 Windows 管理员身份运行时开关 TUN 模式异常
- 修复静默启动与自动轻量模式存在冲突
- 修复进入轻量模式后无法返回主界面
- 切换配置文件偶尔失败的问题
- 修复节点或模式切换出现极大延迟的回归问题
- 修复代理关闭的情况下，网站测试依然会走代理的问题
- 修复 Gemini 解锁测试不准确的情况
- 修复删除订阅后状态栏未更新的问题
-
- 修复 macOS 托盘速率显示样式异常
- 修复订阅 TLS 1.0/1.1 等过旧协议时显示更明确错误原因
- 修复 gzip 压缩订阅响应被当作无效 YAML 导致导入失败的问题
- 修复订阅 URL 使用空密码 Basic Auth 时未发送认证信息的问题
- 修复 Linux 托盘可能与其他 Tauri 程序冲突导致的图标异常
- 修复前端连接页面导致的内存泄漏
- 修复 macOS 12（Monterey）首页 IP 卡片兼容性问题
- 修复首页代理卡片可能错误显示通信异常的问题
- 修复 Fake-IP 模式开启 IPv6 后未生成 fake-ip-range6 的问题
- 修复 DNS 覆写的高级模式无法正常编辑
- 修复部分非标准 WebDAV 服务器在备份目录已存在时的问题
- 修复 Linux 应用内更新问题
- 修复 JS 脚本验证因 console 方法调用导致的执行失败问题
- 修复 macOS 内存压力下 WebView 渲染进程被系统终止引发的白屏与主进程内存泄漏
- 修复全局热键开关设置可能被意外覆盖的问题
- 修复编辑节点时 Base64 解码未能正确处理非 ASCII 字符的问题
- 修复订阅规则编辑器自定义规则偶发显示为空的问题
- 修复开启“允许局域网连接”后，其他局域网设备仍可能无法连接代理的问题
- 修复“允许局域网连接”页面可能无法显示网络接口的问题
- 修复导入包含无效 v2ray-plugin 参数的 ss:// 链接时可能崩溃的问题
- 修复 macOS 托盘图标可能闪烁的问题
- 修复 macOS 应用启动及从菜单栏重新打开时，窗口可能无法正确激活的问题
- 修复 macOS App Translocation 状态下服务安装或启动异常的问题
- 修复异常窗口尺寸被保存后，应用窗口可能无法正常显示的问题
- 修复首页上传和下载总流量统计不准确的问题
- 修复首页当前代理状态偶尔不同步的问题
- 修复 URLTest 代理组未出现在部分代理组选择列表中的问题
- 修复切换代理模式失败时未正确显示错误的问题
- 修复重新加载 Clash 配置后规则页面数据未及时刷新的问题
- 修复全局快捷键隐藏主窗口行为异常的问题
- 修复外部控制器 CORS 编辑时输入框可能丢失焦点的问题
- 修复日志刷新时页面可能被强制滚动到底部的问题
- 修复全局扩展脚本中的通配符配置可能生成无效 YAML 的问题
- 修复代理组筛选后定位及滚动位置恢复异常的问题
- 修复编辑订阅配置时清空 HTTP 请求超时会报错的问题
- 修复纯 IP 连接的主机地址显示错误，并保留目标 IP 为空时的地址回退
- 修复 Windows 管理员模式下启动 TUN 时因等待不可用 Service 导致延迟 30 秒的问题
- 修复内核启动慢导致首页上下跳动的问题
- 修复 VLESS xhttp 链接解析及 IPv6 地址格式问题
- 修复通过普通导入或深链导入订阅后，自动更新任务未及时生效的问题
- 修复链式配置文件首次编辑失败及校验回滚后遗留空文件的问题，并优化文件读取错误提示
修复 macOS 多显示器切换时托盘速率样式不同步
修复 WebSocket 在 onConnected 初始化完成前被保存的问题，避免初始化失败后留下无监听且无法重试的无效连接。
修复 Mihomo API 变更后 inline proxy-provider 被错误过滤的问题，解决节点显示 Unknown 及延迟测试失败的问题
<details>
<summary><strong> 🐞 修复问题 </strong></summary>

- 修复全局模式缺少 `GLOBAL` 策略组，无法单独选择全局出口
- 修复服务模式下，SSH 节点的 `private-key` 使用私钥文件时内核无法启动
- 修复服务模式下，内核更新的 GEO 数据库不会同步回应用目录，导致使用新分类的规则无法通过校验
- 修复订阅的 DNS 配置变化后，「DNS 覆写」实际已关闭但开关仍显示开启且没有提示

**🖥️ Windows**

- Windows：修复安装程序重新安装或覆盖时未提示退出运行中应用，导致卸载报错或覆盖失败

</details>

### ✨ 新增功能

- 升级 Mihomo 内核
- **Mihomo(Meta) 内核升级至 v1.19.29**
- 增加 TrustTunnel、OpenVPN、Tailscale、GostRelay 节点显示支持
- 全局扩展脚本增加恢复默认按钮
- DNS 添加 fake-ip-range6 可配置项
- Linux 无边框窗口支持拖拽调整大小
- 代理组新增筛选、排序、延迟测试和快速定位工具
- 首页当前节点过滤已隐藏的代理组
- 新增混合代理端口冲突自动回退：启动时检测端口占用并持久化可用端口，同时统一首页、设置与系统代理中的生效端口显示
- 新增系统托盘代理组中的「测试延迟」菜单项

</details>

### 🚀 优化改进 </strong>

- 优化订阅错误通知，仅在手动触发时
- 隐藏日志中的订阅信息
- 优化部分界面文案文本
- 优化切换节点时的延迟
- 优化托盘退出快捷键显示
- 优化首次启动节点信息刷新
- Linux 默认使用内置窗口控件
- 实现排除自定义网段的校验
- 移除冗余的自动备份触发条件
- 恢复内置编辑器对 mihomo 配置的语法提示
- 网站测试使用真实 TLS 握手延迟
- 系统代理指示器(图标)使用真实代理状态
- 系统代理开关指示器增加校验是否指向 Verge
- 系统代理开关修改为乐观更新模式，提升用户体验
- 更健壮的服务生命周期管理
- 更健壮的 Mihomo API 通信机制
- 关闭 autofill 弹出窗口
- 改进切换订阅后激活选中节点的逻辑
- 实现代理组粘性滚动列表
- 完善了配置覆写的相关逻辑
- 支持 Provider 节点延迟检测
- 优化页面不可见时的 Mihomo WebSocket 订阅，减少后台资源占用
- 代理组支持分别恢复普通模式和链式代理模式的滚动位置
- 重构改进订阅配置切换逻辑
- 优化大量订阅卡片时的拖拽排序性能

</details>

<details>
<summary><strong> 👙 界面样式 </strong></summary>

- 改进 Sticky Groups 的吸顶阴影、间距和展开/折叠样式
- 优化代理组工具栏和筛选框布局
- TUN 模式设置也遵循 原始配置 < Merge 覆写 < Script 脚本 < GUI
- 优化监听端口冲突检测：代理端口按最终 Runtime 监听范围校验并协调三层持久化，隧道按实际地址与 TCP/UDP 协议检测且保留热重载
- 优化代理数据处理：统一通过单一 IPC 获取有序代理视图，并增强刷新、链路选择、重复判断及异常状态下的稳定性
- 新增 macOS 启动门禁，避免多用户环境下的实例冲突
- 加强 Service 多用户隔离与身份认证，支持安全的 Owner 接管
- 统一系统代理所有权，实现原子化代理切换
- 新增旧版 Service 迁移引导与 Sidecar 安全回退
- 优化核心启动、停止及更新流程，减少竞态与残留进程
- 优化首页当前节点的交互
- 优化端口设置窗口的实现，精简重复代码
- 优化侧边栏流量图表的 CPU 占用

**🖥️ Windows**

- 优化 Windows 服务安全检查未通过时的提示：启动、安装或修复服务时说明原因与内核占用，并提供处理方法

</details>
