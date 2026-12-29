remote-connections = Połączenia
remote-new-connection = Nowe połączenie
remote-search-connections = Szukaj połączeń…
remote-import = Importuj
remote-import-export-tooltip = Importuj lub eksportuj połączenia
remote-edit = Edytuj
remote-cancel = Anuluj
remote-save = Zapisz
remote-delete = Usuń
remote-connect = Połącz
remote-disconnect = Rozłącz
remote-remove = Usuń
remote-name = Nazwa
remote-host = Host
remote-port = Port
remote-username = Nazwa użytkownika
remote-password = Hasło
remote-connection = Połączenie
remote-credentials = Dane uwierzytelniające
remote-jump-host = Host pośredniczący
remote-jump-port = Port hosta pośredniczącego
remote-jump-username = Użytkownik hosta pośredniczącego
remote-display = Ekran
remote-ssh-tunnel = Tunel SSH
remote-port-forwarding = Przekierowanie portów
remote-go-up = Przejdź wyżej
remote-refresh = Odśwież
remote-close-browser = Zamknij przeglądarkę plików
remote-upload-file = Wyślij plik
remote-ask-where-to-save = Pytaj, gdzie zapisywać pobrane pliki
remote-save-screenshot = Zapisz zrzut ekranu…
remote-cancel-transfer = Anuluj transfer
remote-remote-directory = Katalog zdalny
remote-connect-to-the-typed-address = Połącz z wpisanym adresem
remote-send-clipboard-as-keystrokes = Wyślij zawartość schowka jako naciśnięcia klawiszy
remote-remove-saved-ssh-password = Usuń zapisane hasło SSH
remote-saved-ssh-password = Zapisane hasło SSH
remote-saving-credentials = Zapisywanie danych uwierzytelniających
remote-save-disconnect = Zapisz i rozłącz
remote-remote-desktop-rdp = Pulpit zdalny (.rdp)…
remote-remmina-profile = Profil Remmina…
remote-remote-profiles-json = Profile Remote (.json)…
remote-export-all-profiles = Eksportuj wszystkie profile…
remote-keyboard-shortcuts = Skróty klawiszowe
remote-focus-session = Przejdź do sesji
remote-not-in-build = Niedostępne w tej wersji
remote-edit-menu = Edytuj…
remote-wake = Wybudź (WoL)
remote-remove-favorite = Usuń z ulubionych
remote-add-favorite = Dodaj do ulubionych
remote-duplicate = Duplikuj
remote-desktop-input = Sterowanie pulpitem zdalnym. Ctrl+Alt+Shift+Escape zwalnia klawiaturę.
remote-recent-header = Ostatnie połączenia
remote-not-saved = nie zapisano
remote-clear-recents = Wyczyść wszystko
remote-address = Adres
remote-address-placeholder = Nazwa lub adres
remote-retry-endpoint = Ponów zapisywanie { $endpoint }
remote-forget-endpoint = Zapomnij { $endpoint }
remote-address-empty = Wpisz nazwę lub adres.
remote-address-invalid = Wpisz prawidłową nazwę komputera lub adres IP.
remote-address-scheme-error = „{ $scheme }” nie jest schematem połączenia.
remote-address-port-error = „{ $port }” nie jest prawidłowym numerem portu.
remote-just-now = przed chwilą
remote-minutes-ago = { $count ->
    [one] { $count } minutę temu
    [few] { $count } minuty temu
    [many] { $count } minut temu
   *[other] { $count } minuty temu
    }
remote-hours-ago = { $count ->
    [one] { $count } godzinę temu
    [few] { $count } godziny temu
    [many] { $count } godzin temu
   *[other] { $count } godziny temu
    }
remote-days-ago = { $count ->
    [one] { $count } dzień temu
    [few] { $count } dni temu
    [many] { $count } dni temu
   *[other] { $count } dnia temu
    }
remote-rustdesk-peer-key = Klucz publiczny zaufanego hosta
remote-rustdesk-peer-key-hint = Opcjonalny klucz Ed25519 w formacie Base64 dla chronionego hosta. Po ustawieniu klucza nie można przejść na połączenie nieszyfrowane. Zwykłe połączenie bezpośrednio z adresem IP jest nieszyfrowane i wymaga wyraźnej zgody.
remote-rustdesk-peer-id = Identyfikator hosta (opcjonalny przy dostępie bezpośrednim)
remote-moonlight-pin = PIN parowania
remote-moonlight-pair-hint = Przy pierwszym parowaniu wpisz ten sam czterocyfrowy PIN tutaj i na stronie parowania hosta Sunshine. Tożsamość ustalona podczas parowania będzie używana przy kolejnych połączeniach.
remote-moonlight-app-id = Identyfikator aplikacji pulpitu Sunshine (opcjonalny)
remote-moonlight-app-id-hint = Pozostaw puste, aby wybrać aplikację Pulpit na hoście. Wznowienie aktywnej aplikacji wymaga poniższej zgody na multimedia.
remote-moonlight-pair-again = Sparuj ponownie z tym hostem
remote-moonlight-pair-again-hint = PIN zostanie użyty przy następnym połączeniu. Bieżąca tożsamość pozostaje w użyciu do czasu pomyślnego parowania.
remote-native-copy-ready = Skopiowano tekst z hosta zdalnego. Możesz go wkleić.
remote-vnc-sharing-username = Nazwa użytkownika udostępniania
remote-vnc-fingerprint = Odcisk certyfikatu
remote-vnc-fingerprint-hint = Skopiuj odcisk SHA-256 wyświetlany na hoście udostępniającym. Pozostaw puste, aby użyć systemowych urzędów certyfikacji i sprawdzić nazwę hosta.

# Connection failures
remote-failure-password-needed-title = Wymagane hasło
remote-failure-password-needed-body = { $host } prosi o hasło. Wpisz je poniżej, aby połączyć się tym razem. Aby pominąć ten krok w przyszłości, zapisz hasło w ustawieniach połączenia.
remote-failure-password-rejected-title = Hasło nie zostało przyjęte
remote-failure-password-rejected-body = { $host } nie przyjął hasła. Sprawdź je i wpisz ponownie poniżej.
remote-failure-keyring-locked-title = Zapisane hasło jest zablokowane
remote-failure-keyring-locked-body = Pęk kluczy z hasłem do { $host } jest zablokowany. Wpisz hasło poniżej, aby połączyć się tym razem, albo odblokuj pęk kluczy i naciśnij Spróbuj ponownie.
remote-failure-keyring-unavailable-title = Zapisane hasło jest niedostępne
remote-failure-keyring-unavailable-body = Nie można odczytać zapisanego hasła do { $host }, ponieważ systemowy pęk kluczy jest niedostępny. Wpisz hasło poniżej, aby połączyć się tym razem.
remote-failure-keyring-denied-title = Zapisane hasło nie zostało udostępnione
remote-failure-keyring-denied-body = Systemowy pęk kluczy nie udostępnił hasła do { $host }. Wpisz hasło poniżej, aby połączyć się tym razem, albo zezwól na dostęp w pęku kluczy i naciśnij Spróbuj ponownie.
remote-failure-host-not-found-title = Nie znaleziono komputera
remote-failure-host-not-found-body = Nie znaleziono komputera o nazwie { $host }. Sprawdź adres i połączenie sieciowe, a następnie naciśnij Spróbuj ponownie.
remote-failure-connection-refused-title = Połączenie odrzucone
remote-failure-connection-refused-body = { $host } odrzucił połączenie. Sprawdź, czy dostęp zdalny jest tam włączony i czy port jest poprawny, a następnie naciśnij Spróbuj ponownie.
remote-failure-unreachable-title = Komputer nieosiągalny
remote-failure-unreachable-body = { $host } jest nieosiągalny z tej sieci. Sprawdź połączenie sieciowe, a następnie naciśnij Spróbuj ponownie.
remote-failure-timed-out-title = Brak odpowiedzi
remote-failure-timed-out-body = { $host } nie odpowiedział na czas. Sprawdź, czy jest włączony i dostępny, a następnie naciśnij Spróbuj ponownie.
remote-failure-secure-channel-title = Bezpieczne połączenie nie powiodło się
remote-failure-secure-channel-body = Nie można zweryfikować bezpiecznego połączenia z { $host }. Sprawdź ustawienia certyfikatu tego połączenia.
remote-failure-unknown-certificate-title = Czy to właściwy komputer?
remote-failure-unknown-certificate-body = { $host } to nowy komputer dla Remote. Porównaj ten odcisk z certyfikatem widocznym na tamtym komputerze w Ustawieniach, w sekcji Udostępnianie pulpitu. Połącz się tylko wtedy, gdy są zgodne.
remote-failure-certificate-trust = Zaufaj i połącz
remote-failure-closed-title = Połączenie zamknięte
remote-failure-closed-body = { $host } zamknął połączenie, zanim pojawił się pulpit. Naciśnij Spróbuj ponownie.
remote-failure-unsupported-title = Nieobsługiwane
remote-failure-unsupported-body = { $host } wymaga metody logowania, której Remote nie obsługuje.
remote-failure-declined-title = Połączenie nie zostało rozpoczęte
remote-failure-declined-body = Połączenie z { $host } nie zostało rozpoczęte.
remote-failure-other-title = Nie można połączyć
remote-failure-other-body = Połączenie z { $host } nie powiodło się. Naciśnij Spróbuj ponownie albo otwórz Szczegóły, aby dowiedzieć się więcej.
remote-failure-details = Szczegóły
remote-failure-password-connect = Połącz z hasłem
remote-resize-failed = Nie udało się zmienić rozmiaru pulpitu zdalnego. Spróbuj dostosować ekran na komputerze zdalnym.
remote-moonlight-udp-note = Moonlight wymaga UDP. Użyj sieci VPN; zwykłe przekierowanie TCP przez SSH nie przeniesie jego strumienia.
remote-protocols-summary = VNC, RDP, SPICE, dostęp RustDesk bezpośredni lub przez ID/przekaźnik oraz sparowane pulpity Sunshine/Moonlight. Tunele SSH są dostępne dla połączeń TCP.
remote-rustdesk-host-hint = Hosty liczbowe automatycznie używają wyszukiwania po ID. Puste ustawienia serwera oznaczają oficjalną usługę RustDesk.
remote-ssh-jump-host-hint = Najpierw tunel przez ten host. Puste pole oznacza brak tunelu.
remote-ssh-key-hint = Puste pole używa agenta SSH lub kluczy domyślnych. Klucze hosta muszą już być zaufane w OpenSSH.
remote-ssh-password-unsupported = Logowanie hasłem nie jest obsługiwane w tunelach SSH.
remote-ssh-jump-host = Host pośredni SSH
remote-group-path-hint = Ścieżka z ukośnikami do grupowania w pasku bocznym. Puste pole oznacza brak grupy.
remote-disable-clipboard-hint = Nowe sesje tego połączenia zaczynają się z wyłączonym schowkiem.
remote-wol-hint = Dla Wake-on-LAN.
remote-view-only-hint = Nowe sesje zaczynają się jako tylko podgląd: klawiatura i wskaźnik nie są przekazywane.
remote-reconnect-hint = Po nieoczekiwanym rozłączeniu ponawia próby, czekając coraz dłużej.
remote-reconnect-attempts-hint = Ile razy próbować, zanim zrezygnuje.
remote-reconnect-max-delay-hint = Tutaj czas oczekiwania przestaje rosnąć.
remote-moonlight-clipboard-hint = Działanie wpisywania tekstu ze schowka wpisuje go w zdalnej aplikacji. Moonlight nie synchronizuje schowków w żadną stronę.
remote-vnc-tls-hint = Wymaga zaufanego certyfikatu hosta i VeNCrypt 0.2. Odmawia przejścia na tekst jawny.
remote-display-resize-hint = Wymaga, aby host obsługiwał sterowanie ekranem lub agenta gościa SPICE. Wyłączone w sesjach tylko do podglądu.
remote-port-forwarding-hint = Dodatkowe reguły przekierowania TCP działają, gdy to połączenie jest aktywne.
remote-port-forwarding-desc = Reguły tuneli SSH (-L, -R, -D)
remote-port-forwarding-title = Przekierowanie portów
remote-connect-title = Połącz z komputerem
remote-optional = Opcjonalne
remote-username-needed = Ten komputer wymaga nazwy użytkownika.
remote-not-needed = Niepotrzebne przy tym typie połączenia
remote-save-only = Tylko zapisz
remote-type = Typ połączenia
remote-type-automatic = Automatycznie
remote-type-rdp = Pulpit Windows (RDP)
remote-type-vnc = Udostępnianie ekranu (VNC)
remote-type-spice = Maszyna wirtualna (SPICE)
remote-type-moonlight = Strumieniowanie gier (Moonlight)
remote-type-hint = Typ połączenia zostanie znaleziony automatycznie. ({ $types })
remote-type-looking = Szukanie tego komputera…
remote-type-found = Znaleziono: { $type }
remote-type-port = Używa portu { $port }
remote-type-nothing = Brak odpowiedzi. Sprawdź adres albo wybierz typ poniżej.
remote-type-tunnel = Aby użyć tunelu SSH, wybierz typ połączenia.
remote-keep = Zapisz to połączenie
remote-keep-on = Przechowuje hasło w Twojej bazie kluczy.
remote-keep-off = Zapominane po rozłączeniu.
remote-unencrypted = Zezwól na nieszyfrowane połączenie
remote-unencrypted-hint = Inni w sieci mogą widzieć ekran i to, co wpisujesz.
remote-more-options = Więcej opcji
remote-more-options-hint = Port, ekran, tunel SSH
remote-port-in-address = Ustawiony w adresie
remote-port-usual = Zwykły port, chyba że wpiszesz inny.
remote-moonlight-pin-hint = 4 cyfry
