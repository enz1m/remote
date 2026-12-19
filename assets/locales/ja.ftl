remote-connections = 接続
remote-new-connection = 新しい接続
remote-search-connections = 接続を検索…
remote-import = インポート
remote-import-export-tooltip = 接続のインポートまたはエクスポート
remote-edit = 編集
remote-cancel = キャンセル
remote-save = 保存
remote-delete = 削除
remote-connect = 接続
remote-disconnect = 切断
remote-retry = 再試行
remote-forget = 忘れる
remote-remove = 削除
remote-name = 名前
remote-host = ホスト
remote-port = ポート
remote-username = ユーザー名
remote-password = パスワード
remote-connection = 繋がり
remote-credentials = 資格
remote-jump-host = ジャンプホスト
remote-jump-port = ジャンプポート
remote-jump-username = ジャンプユーザー名
remote-display = ディスプレイ
remote-ssh-tunnel = SSH トンネル
remote-port-forwarding = ポートフォワーディング
remote-go-up = 上がる
remote-refresh = 更新
remote-close-browser = ブラウザを閉じる
remote-upload-file = ファイルをアップロードする
remote-ask-where-to-save = ダウンロードを保存する場所を尋ねる
remote-save-screenshot = スクリーンショットを保存…
remote-cancel-transfer = 転送のキャンセル
remote-remote-directory = リモートディレクトリ
remote-connect-to-the-typed-address = 入力したアドレスに接続します
remote-send-clipboard-as-keystrokes = クリップボードをキーストロークとして送信
remote-remove-saved-ssh-password = 保存されている SSH パスワードを削除します
remote-saved-ssh-password = SSH パスワードを保存しました
remote-quick-connect = Quick Connect
remote-saving-credentials = 認証情報の保存
remote-save-disconnect = 保存して切断する
remote-remote-desktop-rdp = リモート デスクトップ (.rdp)…
remote-remmina-profile = Remmina プロフィール…
remote-remote-profiles-json = リモート プロファイル (.json)…
remote-export-all-profiles = すべてのプロファイルをエクスポート…
remote-keyboard-shortcuts = キーボードショートカット
remote-focus-session = フォーカスセッション
remote-not-in-build = このビルドでは使用できません
remote-edit-menu = 編集…
remote-wake = 目覚めてください (WoL)
remote-remove-favorite = お気に入りを削除
remote-add-favorite = お気に入りを追加
remote-duplicate = 重複
remote-desktop-input = リモートデスクトップ入力。 Ctrl+Alt+Shift+Escape でキーボードを解放します
remote-recent-header = 最近のつながり
remote-recent-blurb = 最近のホストに再接続するか、接続として保存します。
remote-save-no-session = 接続として保存 (セッションなし)
remote-not-saved = 保存されていません
remote-clear-recents = すべてクリア
remote-enter-details = 詳細を入力してください…
remote-no-recents = 最近の接続はありません
remote-no-recents-body = 接続するホストがここに表示されます。
remote-address = 住所
remote-address-placeholder = ホストまたはホスト:ポート
remote-address-schemes = ホスト、ホスト:ポート、または { $schemes } URI
remote-connect-endpoint = { $endpoint } に接続します
remote-retry-endpoint = { $endpoint } の保存を再試行してください
remote-forget-endpoint = { $endpoint }のことは忘れてください
remote-address-empty = ホスト、ホスト:ポート、または接続 URI を入力します。
remote-address-no-host = このアドレスにはホスト部分がありません。
remote-address-scheme-error = 「{ $scheme }」は接続スキームではありません。
remote-address-port-error = 「{ $port }」は有効なポート番号ではありません。
remote-address-protocol-error = { $protocol }：このビルドでは利用できません。
remote-just-now = ちょうど今
remote-minutes-ago = { $count ->
    [one]{ $count }分前
   *[other]{ $count }分前
    }
remote-hours-ago = { $count ->
    [one]{ $count } 時間前
   *[other]{ $count }時間前
    }
remote-days-ago = { $count ->
    [one]{ $count } 日前
   *[other]{ $count }日前
    }

remote-rustdesk-peer-key = 信頼できるピアの公開鍵
remote-rustdesk-peer-key-hint = 保護されたエンドポイントのオプションの Base64 Ed25519 キー。構成されたキーは平文のダウングレードを拒否します。標準の直接 IP アクセスは暗号化されていないため、明示的な確認が必要です。
remote-rustdesk-peer-id = ピア ID (直接アクセスの場合はオプション)

remote-moonlight-pin = ペアリング PIN
remote-moonlight-pair-hint = 最初のペアリングでは、ここと Sunshine ホストのペアリング ページに同じ 4 桁の PIN を入力します。ペアになった ID は後の接続で再利用されます。
remote-moonlight-app-id = Sunshine デスクトップ アプリ ID (オプション)
remote-moonlight-app-id-hint = ホストのデスクトップ アプリを選択するには、空のままにします。アクティブなアプリを再開するには、以下のメディアの同意が必要です。
remote-moonlight-pair-again = このホストと再度ペアリングします
remote-moonlight-pair-again-hint = 次の接続で PIN を使用します。既存の ID は、新しいペアリングが成功するまで保持されます。

remote-native-copy-ready = リモートテキストをコピーしました。貼り付け可能です。
remote-vnc-sharing-username = ユーザー名を共有する
remote-vnc-fingerprint = 証明書のフィンガープリント
remote-vnc-fingerprint-hint = 共有ホストに表示されている SHA-256 fingerprint をコピーします。システムの認証局を使用し、ホスト名を確認するには、空白のままにします。

# Connection failures
remote-failure-password-needed-title = パスワードが必要です
remote-failure-password-needed-body = { $host } はパスワードを要求します。今回接続するには以下に入力してください。後でこの手順をスキップするには、接続の設定にパスワードを保存します。
remote-failure-password-rejected-title = パスワードが受け付けられません
remote-failure-password-rejected-body = { $host } はパスワードを受け入れませんでした。内容を確認し、下に再度入力してください。
remote-failure-keyring-locked-title = 保存されたパスワードはロックされています
remote-failure-keyring-locked-body = { $host } のパスワードを保持するキーリングはロックされています。今回接続するには以下のパスワードを入力するか、キーリングのロックを解除して「再試行」を押してください。
remote-failure-keyring-unavailable-title = 保存されたパスワードは使用できません
remote-failure-keyring-unavailable-body = システム キーリングが使用できないため、{ $host } の保存されたパスワードを読み取れませんでした。今回接続するには以下のパスワードを入力してください。
remote-failure-keyring-denied-title = 保存されたパスワードは公開されません
remote-failure-keyring-denied-body = システム キーリングは { $host } のパスワードを解放しませんでした。今回接続するには以下のパスワードを入力するか、キーリングでアクセスを許可して「再試行」を押してください。
remote-failure-host-not-found-title = コンピュータが見つかりません
remote-failure-host-not-found-body = { $host } という名前のコンピューターが見つかりませんでした。アドレスとネットワーク接続を確認し、「再試行」を押してください。
remote-failure-connection-refused-title = 接続拒否
remote-failure-connection-refused-body = { $host } が接続を拒否しました。そこでリモート アクセスがオンになっていること、およびポートが正しいことを確認してから、[再試行] を押します。
remote-failure-unreachable-title = コンピューターに到達できません
remote-failure-unreachable-body = このネットワークから { $host } に到達できません。ネットワーク接続を確認してから、「再試行」を押してください。
remote-failure-timed-out-title = 応答なし
remote-failure-timed-out-body = { $host } は時間内に応答しませんでした。電源が入っていてアクセス可能であることを確認し、[再試行] を押します。
remote-failure-secure-channel-title = 安全な接続に失敗しました
remote-failure-secure-channel-body = { $host } への安全な接続を確認できませんでした。この接続の証明書設定を確認してください。
remote-failure-closed-title = 接続が閉じられました
remote-failure-closed-body = { $host } はデスクトップが表示される前に接続を閉じました。再試行するには、「再試行」を押してください。
remote-failure-unsupported-title = 未対応
remote-failure-unsupported-body = { $host } には、Remote がサポートしていないサインイン方法が必要です。
remote-failure-declined-title = 接続が開始されていません
remote-failure-declined-body = { $host } への接続が開始されませんでした。
remote-failure-other-title = 接続できませんでした
remote-failure-other-body = { $host } への接続に失敗しました。 [再試行] を押して再試行するか、[詳細] を開いて詳細を確認します。
remote-failure-details = 詳細
remote-failure-password-connect = パスワードで接続する
remote-resize-failed = リモート デスクトップのサイズを変更できませんでした。リモート コンピュータのディスプレイを調整してみてください。

remote-moonlight-udp-note = Moonlight には UDP が必要です。 VPN を使用してください。通常の SSH TCP 転送ではストリームをルーティングできません。
remote-protocols-summary = VNC、RDP、SPICE、RustDesk 直接アクセスまたは ID/リレー アクセス、およびペアになった Sunshine/Moonlight デスクトップ。 SSH トンネルは TCP 接続に使用できます。
remote-rustdesk-host-hint = 数値ホストは、ID 検出を自動的に使用します。空のサーバー設定では、公式 RustDesk サービスを使用します。
remote-ssh-jump-host-hint = 最初にこのホストをトンネルします。空はトンネルがないことを意味します。
remote-ssh-key-hint = Empty では、SSH エージェントまたはデフォルトのキーが使用されます。ホスト キーは OpenSSH ですでに信頼されている必要があります。
remote-ssh-password-unsupported = SSH トンネルではパスワード ログインはサポートされていません。
remote-ssh-jump-host = SSH ジャンプホスト
remote-group-path-hint = サイドバーをグループ化するためのスラッシュ区切りのパス。空の場合はグループ化されていません。
remote-disable-clipboard-hint = この接続の新しいセッションは、クリップボードがオフの状態で開始されます。
remote-wol-hint = ウェイクオン-LAN用。
remote-view-only-hint = 新しいセッションは表示のみで開始されます。キーボードやポインタは転送されません。
remote-reconnect-hint = 予期せず切断された後、遅延を増やして再試行してください。
remote-reconnect-attempts-hint = 諦める前に何回試すか。
remote-reconnect-max-delay-hint = ここで遅延の増加が止まります。
remote-moonlight-clipboard-hint = 「クリップボードにテキストを入力」アクションは、リモート アプリに入力します。 Moonlight はクリップボードをどちらの方向にも同期しません。
remote-vnc-tls-hint = 信頼できるホスト証明書と VeNCrypt 0.2 が必要です。平文のダウングレードを拒否します。
remote-display-resize-hint = ホストの表示制御サポートまたは SPICE ゲスト エージェントが必要です。表示専用セッションでは無効になります。
remote-port-forwarding-hint = この接続がアクティブである間、追加の TCP 転送ルールが実行されます。
remote-port-forwarding-desc = SSH トンネル ルール (-L、-R、-D)
remote-port-forwarding-title = ポートフォワーディング
