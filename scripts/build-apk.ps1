# Builds android/ into build/slabdeck.apk with the bare SDK tools (no Gradle, no Android Studio).
# Needs: Android SDK build-tools + one platform, and a JDK (17+).
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
$sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { "$env:LOCALAPPDATA\Android\Sdk" }
$bt = (Get-ChildItem "$sdk\build-tools" | Sort-Object { [version]($_.Name -replace '[^\d.]', '') } | Select-Object -Last 1).FullName
$jar = (Get-ChildItem "$sdk\platforms\*\android.jar" | Sort-Object FullName | Select-Object -Last 1).FullName
$out = "$root\build"
# d8/apksigner need JAVA_HOME; derive it from javac if it's missing or stale (this process only).
if (-not ($env:JAVA_HOME -and (Test-Path "$env:JAVA_HOME\bin\java.exe"))) {
    $env:JAVA_HOME = Split-Path (Split-Path (Get-Command javac).Source)
}

# Native tools don't throw; stop on the first non-zero exit code.
function Assert-Ok($what) { if ($LASTEXITCODE) { throw "$what failed ($LASTEXITCODE)" } }

Remove-Item $out -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force "$out\classes" | Out-Null

# 1. Manifest -> base APK (min 21 = Android 5; target 28 = the reference tablet's real API level)
& "$bt\aapt2.exe" compile --dir "$root\android\res" -o "$out\res.zip"
Assert-Ok "aapt2 compile"
& "$bt\aapt2.exe" link --manifest "$root\android\AndroidManifest.xml" -I $jar -R "$out\res.zip" --auto-add-overlay `
    --min-sdk-version 21 --target-sdk-version 28 -o "$out\unsigned.apk"
Assert-Ok "aapt2 link"

# 2. Java -> .class -> classes.dex
$src = (Get-ChildItem "$root\android\src" -Recurse -Filter *.java).FullName
& javac -nowarn -source 8 -target 8 -classpath $jar -d "$out\classes" $src
Assert-Ok javac
& "$bt\d8.bat" --min-api 21 --lib $jar --output $out (Get-ChildItem "$out\classes" -Recurse -Filter *.class).FullName
Assert-Ok d8

# 3. Add dex, align, sign with the standard debug key (created if missing)
Push-Location $out
& jar uf unsigned.apk classes.dex
Assert-Ok jar
Pop-Location
& "$bt\zipalign.exe" -f 4 "$out\unsigned.apk" "$out\aligned.apk"
Assert-Ok zipalign
$ks = "$env:USERPROFILE\.android\debug.keystore"
if (-not (Test-Path $ks)) {
    New-Item -ItemType Directory -Force (Split-Path $ks) | Out-Null
    & keytool -genkeypair -keystore $ks -storepass android -keypass android -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US"
    Assert-Ok keytool
}
& "$bt\apksigner.bat" sign --ks $ks --ks-pass pass:android --key-pass pass:android --out "$out\slabdeck.apk" "$out\aligned.apk"
Assert-Ok apksigner
Write-Host "OK -> $out\slabdeck.apk"
