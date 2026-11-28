# PowerShell script to verify Rust conversion

Write-Host "🦀 Command-dell Rust Conversion Verification" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$success = $true

# Check Rust installation
Write-Host "📦 Checking Rust installation..." -ForegroundColor Yellow
if (Get-Command cargo -ErrorAction SilentlyContinue) {
    $rustVersion = cargo --version
    Write-Host "  ✅ $rustVersion" -ForegroundColor Green
} else {
    Write-Host "  ❌ Rust not installed" -ForegroundColor Red
    Write-Host "     Install from: https://rustup.rs" -ForegroundColor Gray
    $success = $false
}

# Check workspace structure
Write-Host ""
Write-Host "📁 Checking workspace structure..." -ForegroundColor Yellow

$requiredDirs = @(
    "escrow",
    "repl-cli",
    "backend-rs",
    "sdk-rs"
)

foreach ($dir in $requiredDirs) {
    if (Test-Path $dir) {
        Write-Host "  ✅ $dir/" -ForegroundColor Green
    } else {
        Write-Host "  ❌ $dir/ missing" -ForegroundColor Red
        $success = $false
    }
}

# Check new Rust files
Write-Host ""
Write-Host "📄 Checking new Rust components..." -ForegroundColor Yellow

$rustFiles = @(
    "backend-rs/Cargo.toml",
    "backend-rs/src/main.rs",
    "backend-rs/src/types.rs",
    "backend-rs/src/soroban.rs",
    "sdk-rs/Cargo.toml",
    "sdk-rs/src/lib.rs",
    "sdk-rs/src/client.rs",
    "sdk-rs/src/types.rs",
    "sdk-rs/src/error.rs",
    "sdk-rs/src/wasm.rs"
)

foreach ($file in $rustFiles) {
    if (Test-Path $file) {
        Write-Host "  ✅ $file" -ForegroundColor Green
    } else {
        Write-Host "  ❌ $file missing" -ForegroundColor Red
        $success = $false
    }
}

# Check documentation
Write-Host ""
Write-Host "📚 Checking documentation..." -ForegroundColor Yellow

$docFiles = @(
    "RUST_MIGRATION.md",
    "CONVERSION_SUMMARY.md",
    "docs/RUST_BENEFITS.md",
    "backend-rs/README.md",
    "sdk-rs/README.md"
)

foreach ($file in $docFiles) {
    if (Test-Path $file) {
        Write-Host "  ✅ $file" -ForegroundColor Green
    } else {
        Write-Host "  ❌ $file missing" -ForegroundColor Red
        $success = $false
    }
}

# Check workspace Cargo.toml
Write-Host ""
Write-Host "🔧 Checking workspace configuration..." -ForegroundColor Yellow

$workspaceToml = Get-Content "Cargo.toml" -Raw
if ($workspaceToml -match "backend-rs" -and $workspaceToml -match "sdk-rs") {
    Write-Host "  ✅ Workspace members updated" -ForegroundColor Green
} else {
    Write-Host "  ❌ Workspace not properly configured" -ForegroundColor Red
    $success = $false
}

# Count Rust lines
Write-Host ""
Write-Host "📊 Calculating language distribution..." -ForegroundColor Yellow

$rustFiles = (Get-ChildItem -Path . -Recurse -Filter "*.rs" -File).Count
$tsFiles = (Get-ChildItem -Path . -Recurse -Filter "*.ts" -File).Count
$jsFiles = (Get-ChildItem -Path . -Recurse -Filter "*.js" -File).Count
$pyFiles = (Get-ChildItem -Path . -Recurse -Filter "*.py" -File).Count

Write-Host "  Rust files:       $rustFiles" -ForegroundColor Cyan
Write-Host "  TypeScript files: $tsFiles" -ForegroundColor Gray
Write-Host "  JavaScript files: $jsFiles" -ForegroundColor Gray
Write-Host "  Python files:     $pyFiles" -ForegroundColor Gray

$totalCode = $rustFiles + $tsFiles + $jsFiles + $pyFiles
if ($totalCode -gt 0) {
    $rustPercentage = [math]::Round(($rustFiles / $totalCode) * 100, 1)
} else {
    $rustPercentage = 0
}

Write-Host ""
Write-Host "  📈 Rust percentage: $rustPercentage%" -ForegroundColor $(if ($rustPercentage -ge 90) { "Green" } else { "Yellow" })

# Check build (optional)
Write-Host ""
Write-Host "🔨 Build verification..." -ForegroundColor Yellow
Write-Host "  To verify build, run:" -ForegroundColor Gray
Write-Host "    cargo build --workspace" -ForegroundColor Gray
Write-Host ""
Write-Host "  To build WASM SDK, run:" -ForegroundColor Gray
Write-Host '    cd sdk-rs; wasm-pack build --target web --features wasm' -ForegroundColor Gray

# Summary
Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
if ($success -and $rustPercentage -ge 90) {
    Write-Host "CONVERSION VERIFIED - 90%+ Rust" -ForegroundColor Green
} elseif ($success) {
    Write-Host "Structure verified, but Rust percentage below 90%" -ForegroundColor Yellow
} else {
    Write-Host "Verification failed - check errors above" -ForegroundColor Red
}
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Next steps
Write-Host "📖 Next steps:" -ForegroundColor Yellow
Write-Host "  1. Read RUST_MIGRATION.md for migration guide" -ForegroundColor Gray
Write-Host "  2. Read docs/RUST_BENEFITS.md for performance analysis" -ForegroundColor Gray
Write-Host "  3. Build with: cargo build --workspace" -ForegroundColor Gray
Write-Host "  4. Run backend: cd backend-rs && cargo run" -ForegroundColor Gray
Write-Host "  5. Build WASM: cd sdk-rs; wasm-pack build --target web" -ForegroundColor Gray
Write-Host ""
