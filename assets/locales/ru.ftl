remote-connections = Соединения
remote-new-connection = Новое соединение
remote-search-connections = Поиск связей…
remote-import = Импортировать
remote-import-export-tooltip = Импорт или экспорт соединений
remote-edit = Изменить
remote-cancel = Отмена
remote-save = Сохранить
remote-delete = Удалить
remote-connect = Подключиться
remote-disconnect = Отключиться
remote-retry = Повторить
remote-forget = Забывать
remote-remove = Удалить
remote-name = Имя
remote-host = Хозяин
remote-port = Порт
remote-username = Имя пользователя
remote-password = Пароль
remote-connection = Связь
remote-credentials = Реквизиты для входа
remote-jump-host = Перейти к хосту
remote-jump-port = Переходной порт
remote-jump-username = Перейти к имени пользователя
remote-display = Дисплей
remote-ssh-tunnel = SSH Туннель
remote-port-forwarding = Переадресация портов
remote-go-up = Поднимись
remote-refresh = Обновить
remote-close-browser = Закрыть браузер
remote-upload-file = Загрузить файл
remote-ask-where-to-save = Спросить, где сохранять загрузки
remote-save-screenshot = Сохранить скриншот…
remote-cancel-transfer = Отменить передачу
remote-remote-directory = Удаленный каталог
remote-connect-to-the-typed-address = Подключитесь к введенному адресу
remote-send-clipboard-as-keystrokes = Отправлять буфер обмена как нажатия клавиш
remote-remove-saved-ssh-password = Удалить сохраненный пароль SSH
remote-saved-ssh-password = Пароль SSH сохранен.
remote-quick-connect = Quick Connect
remote-saving-credentials = Сохранение учетных данных
remote-save-disconnect = Сохранить и отключить
remote-remote-desktop-rdp = Удаленный рабочий стол (.rdp)…
remote-remmina-profile = Remmina профиль…
remote-remote-profiles-json = Удаленные профили (.json)…
remote-export-all-profiles = Экспортировать все профили…
remote-keyboard-shortcuts = Сочетания клавиш
remote-focus-session = Фокус-сессия
remote-not-in-build = Недоступно в этой сборке
remote-edit-menu = Редактировать…
remote-wake = Пробуждение (WoL)
remote-remove-favorite = Удалить избранное
remote-add-favorite = Добавить в избранное
remote-duplicate = Дублировать
remote-desktop-input = Ввод удаленного рабочего стола; Ctrl+Alt+Shift+Escape освобождает клавиатуру.
remote-recent-header = Недавние связи
remote-recent-blurb = Повторно подключитесь к недавнему хосту или сохраните его как соединение.
remote-save-no-session = Сохранить как соединение (без сеанса)
remote-not-saved = не сохранено
remote-clear-recents = Очистить все
remote-enter-details = Введите детали…
remote-no-recents = Нет недавних подключений
remote-no-recents-body = Здесь появятся хосты, к которым вы подключаетесь.
remote-address = Адрес
remote-address-placeholder = хост или хост:порт
remote-address-schemes = хост, хост:порт или { $schemes } URI
remote-connect-endpoint = Подключитесь к { $endpoint }
remote-retry-endpoint = Повторите попытку сохранения { $endpoint }.
remote-forget-endpoint = Забудьте { $endpoint }
remote-address-empty = Введите хост, хост:порт или соединение URI.
remote-address-no-host = Этот адрес не имеет хостовой части.
remote-address-scheme-error = «{ $scheme }» не является схемой подключения.
remote-address-port-error = «{ $port }» не является допустимым номером порта.
remote-address-protocol-error = { $protocol }: Недоступно в этой сборке.
remote-just-now = прямо сейчас
remote-minutes-ago = { $count ->
    [one]{ $count } минуту назад
   *[other]{ $count } минут назад
    }
remote-hours-ago = { $count ->
    [one]{ $count } час назад
   *[other]{ $count } часов назад
    }
remote-days-ago = { $count ->
    [one]{ $count } день назад
   *[other]{ $count } дней назад
    }

remote-rustdesk-peer-key = Открытый ключ доверенного узла
remote-rustdesk-peer-key-hint = Необязательный ключ Base64 Ed25519 для защищенной конечной точки. Настроенный ключ отказывается от понижения версии в виде открытого текста. Стандартный прямой доступ по IP не зашифрован и требует явного подтверждения.
remote-rustdesk-peer-id = Узел ID (необязательно для прямого доступа)

remote-moonlight-pin = Сопряжение PIN
remote-moonlight-pair-hint = Для первого сопряжения введите один и тот же четырехзначный PIN здесь и на странице сопряжения хоста Sunshine. Парный идентификатор повторно используется при последующих подключениях.
remote-moonlight-app-id = Sunshine настольное приложение ID (необязательно)
remote-moonlight-app-id-hint = Оставьте пустым, чтобы выбрать настольное приложение хоста. Для возобновления работы активного приложения требуется согласие мультимедиа, указанное ниже.
remote-moonlight-pair-again = Подключитесь снова к этому хосту
remote-moonlight-pair-again-hint = Использует PIN при следующем соединении. Существующая идентичность сохраняется до тех пор, пока новое соединение не будет успешным.

remote-native-copy-ready = Удаленный текст скопирован. Готов к вставке.
remote-vnc-sharing-username = Совместное использование имени пользователя
remote-vnc-fingerprint = Отпечаток сертификата
remote-vnc-fingerprint-hint = Скопируйте SHA-256 fingerprint, показанный на общем хосте. Оставьте пустым, чтобы использовать центры сертификации системы и проверить имя хоста.

# Connection failures
remote-failure-password-needed-title = Требуется пароль
remote-failure-password-needed-body = { $host } запрашивает пароль. Введите его ниже, чтобы подключиться на этот раз. Чтобы пропустить этот шаг в дальнейшем, сохраните пароль в настройках подключения.
remote-failure-password-rejected-title = Пароль не принят
remote-failure-password-rejected-body = { $host } не принял пароль. Проверьте его и введите еще раз ниже.
remote-failure-keyring-locked-title = Сохраненный пароль заблокирован
remote-failure-keyring-locked-body = Связка ключей, содержащая пароль для { $host }, заблокирована. Введите пароль ниже, чтобы подключиться в этот раз, или разблокируйте брелок и нажмите «Повторить».
remote-failure-keyring-unavailable-title = Сохраненный пароль недоступен
remote-failure-keyring-unavailable-body = Сохраненный пароль для { $host } не удалось прочитать, поскольку системный набор ключей недоступен. Введите пароль ниже, чтобы подключиться на этот раз.
remote-failure-keyring-denied-title = Сохраненный пароль не разблокирован
remote-failure-keyring-denied-body = Системный брелок не предоставил пароль для { $host }. Введите пароль ниже, чтобы подключиться в этот раз, или разрешите доступ в связке ключей и нажмите «Повторить».
remote-failure-host-not-found-title = Компьютер не найден
remote-failure-host-not-found-body = Компьютер с именем { $host } не найден. Проверьте адрес и сетевое подключение, затем нажмите «Повторить».
remote-failure-connection-refused-title = В соединении отказано
remote-failure-connection-refused-body = { $host } отказался от соединения. Убедитесь, что там включен удаленный доступ и правильно указан порт, затем нажмите «Повторить».
remote-failure-unreachable-title = Компьютер недоступен
remote-failure-unreachable-body = { $host } недоступен из этой сети. Проверьте сетевое подключение и нажмите «Повторить».
remote-failure-timed-out-title = Нет ответа
remote-failure-timed-out-body = { $host } не ответил вовремя. Убедитесь, что он включен и доступен, затем нажмите «Повторить».
remote-failure-secure-channel-title = Безопасное соединение не удалось
remote-failure-secure-channel-body = Безопасное соединение с { $host } не удалось проверить. Проверьте настройки сертификата этого соединения.
remote-failure-closed-title = Соединение закрыто
remote-failure-closed-body = { $host } закрыл соединение до появления рабочего стола. Нажмите «Повторить», чтобы повторить попытку.
remote-failure-unsupported-title = Не поддерживается
remote-failure-unsupported-body = { $host } требует метода входа, который Remote не поддерживает.
remote-failure-declined-title = Соединение не началось
remote-failure-declined-body = Соединение с { $host } не было запущено.
remote-failure-other-title = Не удалось подключиться
remote-failure-other-body = Соединение с { $host } не удалось. Нажмите «Повторить», чтобы повторить попытку, или откройте «Подробности», чтобы получить дополнительную информацию.
remote-failure-details = Подробности
remote-failure-password-connect = Подключиться с паролем
remote-resize-failed = Удаленный рабочий стол не смог изменить размер. Попробуйте настроить отображение на удаленном компьютере.

remote-moonlight-udp-note = Moonlight требует UDP. Используйте VPN; обычная пересылка SSH TCP не может маршрутизировать свой поток.
remote-protocols-summary = VNC, RDP, SPICE, RustDesk прямой или ID/реле доступ, а также парные рабочие столы Sunshine/Moonlight. Туннели SSH доступны для соединений TCP.
remote-rustdesk-host-hint = Числовые хосты автоматически используют обнаружение ID. Пустые настройки сервера используют официальный сервис RustDesk.
remote-ssh-jump-host-hint = Сначала туннелируйте через этот хост. Пустой означает отсутствие туннеля.
remote-ssh-key-hint = Empty использует ваш агент SSH или ключи по умолчанию. Ключи хоста уже должны быть доверенными в OpenSSH.
remote-ssh-password-unsupported = Вход по паролю не поддерживается для туннелей SSH.
remote-ssh-jump-host = SSH переходный хост
remote-group-path-hint = Путь для группировки боковой панели, разделенный косой чертой. Пусто — разгруппировано.
remote-disable-clipboard-hint = Новые сеансы для этого соединения начинаются с отключенным буфером обмена.
remote-wol-hint = Для Wake-on-LAN.
remote-view-only-hint = Новые сеансы начинаются только для просмотра: ни клавиатура, ни указатель не перенаправляются.
remote-reconnect-hint = После неожиданного отключения повторите попытку с нарастающей задержкой.
remote-reconnect-attempts-hint = Сколько раз попробовать, прежде чем сдаться.
remote-reconnect-max-delay-hint = Здесь задержка перестает расти.
remote-moonlight-clipboard-hint = Действие «Ввести текст из буфера обмена» вводится в удаленное приложение. Moonlight не синхронизирует буфер обмена ни в одном направлении.
remote-vnc-tls-hint = Требуется сертификат доверенного хоста и VeNCrypt 0.2. Отказывает в понижении версии открытого текста.
remote-display-resize-hint = Требуется поддержка управления отображением на хосте или гостевой агент SPICE. Отключено в сеансах только для просмотра.
remote-port-forwarding-hint = Дополнительные правила переадресации TCP выполняются, пока это соединение активно.
remote-port-forwarding-desc = SSH правила туннеля (-L, -R, -D)
remote-port-forwarding-title = Переадресация портов
