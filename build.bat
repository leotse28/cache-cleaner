@echo off
call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1
cd /d "C:\Users\BY\OpencodeProjects\清理电脑垃圾"
set CARGO_HOME=C:\Users\BY\.config\opencode\RustEnv\cargo
set RUSTUP_HOME=C:\Users\BY\.config\opencode\RustEnv\rustup
set PATH=%CARGO_HOME%\bin;%PATH%
set HTTP_PROXY=http://127.0.0.1:2080
set HTTPS_PROXY=http://127.0.0.1:2080
echo === cargo build --release ===
cargo build --release
echo BUILD_EXIT=%ERRORLEVEL%
