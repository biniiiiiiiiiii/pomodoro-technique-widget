$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
node design/atlas.mjs
if ($LASTEXITCODE) { throw 'Atlas build failed' }
pnpm build
if ($LASTEXITCODE) { throw 'Frontend build failed' }
cargo build --release --locked --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol
if ($LASTEXITCODE) { throw 'Settings build failed' }
cargo build --release --locked --manifest-path native/Cargo.toml
if ($LASTEXITCODE) { throw 'Native build failed' }
New-Item -Force -ItemType Directory hybrid | Out-Null
Copy-Item native/target/release/tomato-native.exe hybrid/Buddy.exe
Copy-Item src-tauri/target/release/tomato-buddy.exe hybrid/Settings.exe
Copy-Item src-tauri/target/release/WebView2Loader.dll hybrid
Copy-Item src-tauri/icons/icon.ico hybrid
