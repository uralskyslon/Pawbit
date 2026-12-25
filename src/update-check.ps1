$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
Add-Type -AssemblyName System.Windows.Forms
function Notice($text) {
    [System.Windows.Forms.MessageBox]::Show($text, 'Pawbit', 'OK', 'Information') | Out-Null
}
function Get-Asset($release, $name) {
    $items = @($release.assets | Where-Object name -eq $name)
    if ($items.Count -ne 1) { return $null }
    return $items[0]
}
function Get-VerifiedAsset($asset, $destination) {
    if ($null -eq $asset -or $asset.digest -notmatch '^sha256:([a-fA-F0-9]{64})$') {
        throw 'В релизе отсутствует файл с контрольной суммой SHA-256.'
    }
    $expected = $Matches[1].ToLowerInvariant()
    Invoke-WebRequest -UseBasicParsing -Uri $asset.browser_download_url -OutFile $destination -TimeoutSec 120
    $actual = (Get-FileHash $destination -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $expected) {
        Remove-Item $destination -Force -ErrorAction SilentlyContinue
        throw 'Контрольная сумма загруженного файла не совпала.'
    }
}
try {
    $r = Invoke-RestMethod -Uri 'https://api.github.com/repos/uralskyslon/Pawbit/releases/latest' -Headers @{ 'User-Agent'='Pawbit' } -TimeoutSec 20
    $v = [version]($r.tag_name -replace '^v','')
    $currentVersion = [version]$env:PAWBIT_VERSION
    if ([string]::IsNullOrWhiteSpace($env:PAWBIT_EXE_PATH) -or !(Test-Path -LiteralPath $env:PAWBIT_EXE_PATH)) {
        throw 'Не удалось определить установленный файл Pawbit.exe.'
    }

    $localHash = (Get-FileHash -LiteralPath $env:PAWBIT_EXE_PATH -Algorithm SHA256).Hash.ToLowerInvariant()
    $dir = Join-Path ([IO.Path]::GetTempPath()) ('Pawbit-update-' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory $dir | Out-Null

    # New releases publish a checksum manifest. Older releases are supported via the verified ZIP.
    $manifestAsset = Get-Asset $r 'Pawbit.exe.sha256'
    if ($null -ne $manifestAsset) {
        $manifest = Join-Path $dir 'Pawbit.exe.sha256'
        Get-VerifiedAsset $manifestAsset $manifest
        $remoteHash = (Get-Content -LiteralPath $manifest -Raw).Trim().ToLowerInvariant()
        if ($remoteHash -notmatch '^[a-f0-9]{64}$') { throw 'Файл SHA-256 релиза имеет неверный формат.' }
    } else {
        $zipAsset = Get-Asset $r 'Pawbit-Windows.zip'
        $zip = Join-Path $dir 'Pawbit-Windows.zip'
        Get-VerifiedAsset $zipAsset $zip
        $unpack = Join-Path $dir 'portable'
        Expand-Archive -LiteralPath $zip -DestinationPath $unpack -Force
        $remoteExe = Join-Path $unpack 'Pawbit.exe'
        if (!(Test-Path -LiteralPath $remoteExe)) { throw 'В архиве релиза не найден Pawbit.exe.' }
        $remoteHash = (Get-FileHash -LiteralPath $remoteExe -Algorithm SHA256).Hash.ToLowerInvariant()
    }

    $binaryChanged = $localHash -ne $remoteHash
    $versionChanged = $v -gt $currentVersion
    if (!$binaryChanged -and !$versionChanged) {
        if ($env:PAWBIT_MANUAL -eq '1') { Notice 'Установлена актуальная версия. Файл программы совпадает с GitHub.' }
        Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
        exit
    }

    $installerAsset = Get-Asset $r 'Pawbit-Setup.exe'
    $installer = Join-Path $dir 'Pawbit-Setup.exe'
    Get-VerifiedAsset $installerAsset $installer

    if ($binaryChanged -and !$versionChanged) {
        $reason = 'SHA-256 файла программы изменился'
    } elseif ($binaryChanged) {
        $reason = 'доступна новая версия и изменился файл программы'
    } else {
        $reason = 'доступна новая версия'
    }
    if ($env:PAWBIT_AUTO_INSTALL -eq '1') {
        Start-Process -FilePath $installer -ArgumentList '/update'
    } else {
        $answer = [System.Windows.Forms.MessageBox]::Show("Обнаружено обновление ($reason). Версия релиза: $v. Установщик скачан и проверен. Установить сейчас?", 'Pawbit', 'YesNo', 'Question')
        if ($answer -eq 'Yes') { Start-Process -FilePath $installer }
    }
} catch {
    if ($env:PAWBIT_MANUAL -eq '1') { Notice ("Проверка обновлений не удалась. " + $_.Exception.Message) }
}