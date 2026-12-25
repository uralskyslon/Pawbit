$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
Add-Type -AssemblyName System.Windows.Forms
function Notice($text) {
    [System.Windows.Forms.MessageBox]::Show($text, 'Pawbit', 'OK', 'Information') | Out-Null
}
try {
    $r = Invoke-RestMethod -Uri 'https://api.github.com/repos/uralskyslon/Pawbit/releases/latest' -Headers @{ 'User-Agent'='Pawbit' } -TimeoutSec 20
    $v = [version]($r.tag_name -replace '^v','')
    if ($v -le [version]$env:PAWBIT_VERSION) {
        if ($env:PAWBIT_MANUAL -eq '1') { Notice 'Установлена актуальная версия.' }
        exit
    }
    $asset = @($r.assets | Where-Object name -eq 'Pawbit-Setup.exe')
    if ($asset.Count -ne 1 -or $asset[0].digest -notmatch '^sha256:([a-fA-F0-9]{64})$') {
        throw 'В релизе отсутствует установщик с SHA-256.'
    }
    $hash = $Matches[1]
    $url = $asset[0].browser_download_url
    if ($url -notmatch '^https://github.com/uralskyslon/Pawbit/releases/download/') { throw 'Неверный адрес файла.' }
    $dir = Join-Path ([IO.Path]::GetTempPath()) ('Pawbit-update-' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory $dir | Out-Null
    $file = Join-Path $dir 'Pawbit-Setup.exe'
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $file -TimeoutSec 120
    if ((Get-FileHash $file -Algorithm SHA256).Hash -ne $hash) { Remove-Item $file; throw 'Контрольная сумма не совпала.' }
    if ($env:PAWBIT_AUTO_INSTALL -eq '1') {
        Start-Process -FilePath $file -ArgumentList '/update'
    } else {
        $answer = [System.Windows.Forms.MessageBox]::Show("Обновление $v скачано и проверено. Установить сейчас?", 'Pawbit', 'YesNo', 'Question')
        if ($answer -eq 'Yes') { Start-Process -FilePath $file }
    }
} catch {
    if ($env:PAWBIT_MANUAL -eq '1') { Notice ("Проверка обновлений не удалась. " + $_.Exception.Message) }
}
