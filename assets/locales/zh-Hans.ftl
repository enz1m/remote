remote-connections = 连接
remote-new-connection = 新建连接
remote-search-connections = 搜索连接…
remote-import = 导入
remote-import-export-tooltip = 导入或导出连接
remote-edit = 编辑
remote-cancel = 取消
remote-save = 保存
remote-delete = 删除
remote-connect = 连接
remote-disconnect = 断开连接
remote-retry = 重试
remote-forget = 忘记
remote-remove = 移除
remote-name = 名称
remote-host = 主机
remote-port = 端口
remote-username = 用户名
remote-password = 密码
remote-connection = 连接
remote-credentials = 凭据
remote-jump-host = 跳板主机
remote-jump-port = 跳板端口
remote-jump-username = 跳板用户名
remote-display = 显示器
remote-ssh-tunnel = SSH 隧道
remote-port-forwarding = 端口转发
remote-go-up = 向上一级
remote-refresh = 刷新
remote-close-browser = 关闭浏览器
remote-upload-file = 上传文件
remote-ask-where-to-save = 询问下载保存位置
remote-save-screenshot = 保存截屏…
remote-cancel-transfer = 取消传输
remote-remote-directory = 远程目录
remote-connect-to-the-typed-address = 连接到输入的地址
remote-send-clipboard-as-keystrokes = 将剪贴板作为按键发送
remote-remove-saved-ssh-password = 移除已保存的 SSH 密码
remote-saved-ssh-password = 已保存的 SSH 密码
remote-quick-connect = 快速连接
remote-saving-credentials = 正在保存凭据
remote-save-disconnect = 保存并断开连接
remote-remote-desktop-rdp = 远程桌面（.rdp）…
remote-remmina-profile = Remmina 配置文件…
remote-remote-profiles-json = 远程配置文件（.json）…
remote-export-all-profiles = 导出所有配置文件…
remote-keyboard-shortcuts = 键盘快捷键
remote-focus-session = 聚焦会话
remote-not-in-build = 此构建中不可用
remote-edit-menu = 编辑…
remote-wake = 唤醒（WoL）
remote-remove-favorite = 取消收藏
remote-add-favorite = 添加收藏
remote-duplicate = 创建副本
remote-desktop-input = 远程桌面输入；Ctrl+Alt+Shift+Escape 释放键盘
remote-recent-header = 最近连接
remote-recent-blurb = 重新连接最近的主机，或将其保存为连接。
remote-save-no-session = 保存为连接（无会话）
remote-not-saved = 未保存
remote-clear-recents = 全部清除
remote-enter-details = 输入详情…
remote-no-recents = 没有最近连接
remote-no-recents-body = 你连接的主机会显示在这里。
remote-address = 地址
remote-address-placeholder = 主机或主机:端口
remote-address-schemes = 主机、主机:端口或 { $schemes } URI
remote-connect-endpoint = 连接到 { $endpoint }
remote-retry-endpoint = 重试保存 { $endpoint }
remote-forget-endpoint = 忘记 { $endpoint }
remote-address-empty = 请输入主机、主机:端口或连接 URI。
remote-address-no-host = 该地址没有主机部分。
remote-address-scheme-error = “{ $scheme }”不是连接协议。
remote-address-port-error = “{ $port }”不是有效的端口号。
remote-address-protocol-error = { $protocol }：此构建中不可用。
remote-just-now = 刚刚
remote-minutes-ago = { $count ->
    [one] { $count } 分钟前
   *[other] { $count } 分钟前
    }
remote-hours-ago = { $count ->
    [one] { $count } 小时前
   *[other] { $count } 小时前
    }
remote-days-ago = { $count ->
    [one] { $count } 天前
   *[other] { $count } 天前
    }

remote-rustdesk-peer-key = 受信任对端的公钥
remote-rustdesk-peer-key-hint = 用于受保护端点的可选 Base64 Ed25519 密钥。配置密钥后会拒绝明文降级。标准的直接 IP 访问不加密，需要明确确认。
remote-rustdesk-peer-id = 对端 ID（直接访问时可选）

remote-moonlight-pin = 配对 PIN
remote-moonlight-pair-hint = 首次配对时，请在此处和 Sunshine 主机的配对页面输入相同的四位 PIN。之后的连接会复用已配对的身份。
remote-moonlight-app-id = Sunshine 桌面应用 ID（可选）
remote-moonlight-app-id-hint = 留空以选择主机的桌面应用。恢复正在运行的应用需要下方的媒体许可。
remote-moonlight-pair-again = 与此主机重新配对
remote-moonlight-pair-again-hint = 下次连接时使用 PIN。在新配对成功前保留现有身份。

remote-native-copy-ready = 远程文本已复制。可以粘贴。
remote-vnc-sharing-username = 共享用户名
remote-vnc-fingerprint = 证书指纹
remote-vnc-fingerprint-hint = 复制共享主机上显示的 SHA-256 指纹。留空以使用系统证书颁发机构并检查主机名。

# 连接失败
remote-failure-password-needed-title = 需要密码
remote-failure-password-needed-body = { $host } 要求输入密码。请在下方输入以进行本次连接。要以后跳过此步骤，请在连接设置中保存密码。
remote-failure-password-rejected-title = 密码未被接受
remote-failure-password-rejected-body = { $host } 未接受密码。请检查并在下方重新输入。
remote-failure-keyring-locked-title = 已保存的密码已锁定
remote-failure-keyring-locked-body = 保存 { $host } 密码的密钥环已锁定。请在下方输入密码以进行本次连接，或解锁密钥环并按“重试”。
remote-failure-keyring-unavailable-title = 已保存的密码不可用
remote-failure-keyring-unavailable-body = 系统密钥环不可用，无法读取 { $host } 的已保存密码。请在下方输入密码以进行本次连接。
remote-failure-keyring-denied-title = 已保存的密码未释放
remote-failure-keyring-denied-body = 系统密钥环未释放 { $host } 的密码。请在下方输入密码以进行本次连接，或在密钥环中允许访问并按“重试”。
remote-failure-host-not-found-title = 找不到电脑
remote-failure-host-not-found-body = 找不到名为 { $host } 的电脑。请检查地址和网络连接，然后按“重试”。
remote-failure-connection-refused-title = 连接被拒绝
remote-failure-connection-refused-body = { $host } 拒绝了连接。请检查该电脑是否已开启远程访问以及端口是否正确，然后按“重试”。
remote-failure-unreachable-title = 无法访问电脑
remote-failure-unreachable-body = 无法从此网络访问 { $host }。请检查网络连接，然后按“重试”。
remote-failure-timed-out-title = 无响应
remote-failure-timed-out-body = { $host } 未及时响应。请检查其是否已开机且可以访问，然后按“重试”。
remote-failure-secure-channel-title = 安全连接失败
remote-failure-secure-channel-body = 无法验证与 { $host } 的安全连接。请检查此连接的证书设置。
remote-failure-closed-title = 连接已关闭
remote-failure-closed-body = { $host } 在桌面出现前关闭了连接。请按“重试”再次尝试。
remote-failure-unsupported-title = 不支持
remote-failure-unsupported-body = { $host } 要求使用远程桌面不支持的登录方法。
remote-failure-declined-title = 连接未启动
remote-failure-declined-body = 未启动与 { $host } 的连接。
remote-failure-other-title = 无法连接
remote-failure-other-body = 与 { $host } 的连接失败。请按“重试”再次尝试，或打开详情了解更多信息。
remote-failure-details = 详情
remote-failure-password-connect = 使用密码连接
remote-resize-failed = 远程桌面无法调整大小。请尝试调整远程电脑上的显示器设置。

remote-moonlight-udp-note = Moonlight 需要 UDP。请使用 VPN；普通 SSH TCP 转发无法路由其流。
remote-protocols-summary = VNC、RDP、SPICE、RustDesk 直接或 ID/中继访问，以及已配对的 Sunshine/Moonlight 桌面。TCP 连接可使用 SSH 隧道。
remote-rustdesk-host-hint = 数字主机会自动使用 ID 发现。服务器设置留空则使用 RustDesk 官方服务。
remote-ssh-jump-host-hint = 先通过此主机建立隧道。留空表示不使用隧道。
remote-ssh-key-hint = 留空以使用 SSH 代理或默认密钥。主机密钥必须已在 OpenSSH 中受信任。
remote-ssh-password-unsupported = SSH 隧道不支持密码登录。
remote-ssh-jump-host = SSH 跳板主机
remote-group-path-hint = 以斜杠分隔的侧栏分组路径。留空则不分组。
remote-disable-clipboard-hint = 此连接的新会话启动时关闭剪贴板。
remote-wol-hint = 用于网络唤醒。
remote-view-only-hint = 新会话以仅查看模式启动：不转发键盘或指针。
remote-reconnect-hint = 意外断开后，以逐渐增加的延迟重试。
remote-reconnect-attempts-hint = 放弃前的尝试次数。
remote-reconnect-max-delay-hint = 延迟在此处停止增长。
remote-moonlight-clipboard-hint = “输入剪贴板文本”操作会向远程应用输入文本。Moonlight 不同步任一方向的剪贴板。
remote-vnc-tls-hint = 需要受信任的主机证书和 VeNCrypt 0.2。拒绝明文降级。
remote-display-resize-hint = 需要主机显示器控制支持或 SPICE 来宾代理。仅查看会话中禁用。
remote-port-forwarding-hint = 此连接处于活动状态时，运行额外的 TCP 转发规则。
remote-port-forwarding-desc = SSH 隧道规则（-L、-R、-D）
remote-port-forwarding-title = 端口转发
