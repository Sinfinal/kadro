$ErrorActionPreference = "Stop"

$Repo = "Sinfinal/kadro"
$Version = if ($env:KADRO_VERSION) { $env:KADRO_VERSION } else { "latest" }
$InstallDir = if ($env:KADRO_INSTALL_DIR) { $env:KADRO_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "kadro\bin" }
$Archive = "kadro-windows-x86_64.zip"

$BaseUrl = if ($Version -eq "latest") {
    "https://github.com/$Repo/releases/latest/download"
} else {
    "https://github.com/$Repo/releases/download/$Version"
}

$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("kadro-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TmpDir | Out-Null

try {
    $ZipPath = Join-Path $TmpDir $Archive
    Write-Host "Downloading Kadro ($Archive) from $BaseUrl..."
    Invoke-WebRequest -Uri "$BaseUrl/$Archive" -OutFile $ZipPath

    $SumsPath = Join-Path $TmpDir "SHA256SUMS.txt"
    try {
        Invoke-WebRequest -Uri "$BaseUrl/SHA256SUMS.txt" -OutFile $SumsPath
        $Line = (Get-Content $SumsPath | Where-Object { $_ -match "\s+$Archive$" } | Select-Object -First 1)
        if ($Line) {
            $Expected = ($Line -split "\s+")[0].ToLowerInvariant()
            $Actual = (Get-FileHash -Algorithm SHA256 $ZipPath).Hash.ToLowerInvariant()
            if ($Actual -ne $Expected) {
                throw "SHA256 mismatch! Expected $Expected, got $Actual"
            }
            Write-Host "Verified SHA256 checksum."
        }
    } catch {
        Write-Warning "Skipping SHA256 check: $($_.Exception.Message)"
    }

    Expand-Archive -Path $ZipPath -DestinationPath $TmpDir -Force
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item (Join-Path $TmpDir "kadro.exe") (Join-Path $InstallDir "kadro.exe") -Force

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if (-not $UserPath -or ($UserPath -split ";" | Where-Object { $_ -ieq $InstallDir }).Count -eq 0) {
        $NewPath = if ($UserPath) { "$UserPath;$InstallDir" } else { $InstallDir }
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        Write-Host "Added $InstallDir to your User PATH (restart terminal to apply)."
    }

    Write-Host "Installed Kadro to $(Join-Path $InstallDir 'kadro.exe')"
    & (Join-Path $InstallDir "kadro.exe") --version
} finally {
    Remove-Item -Recurse -Force $TmpDir -ErrorAction SilentlyContinue
}
