# Quick GitHub Authentication Helper

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "  GitHub Authentication Helper" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Choose your authentication method:" -ForegroundColor Yellow
Write-Host ""
Write-Host "  1. Web Browser Login (easiest)" -ForegroundColor White
Write-Host "  2. Personal Access Token" -ForegroundColor White
Write-Host "  3. Check current status" -ForegroundColor White
Write-Host ""

$choice = Read-Host "Enter choice (1, 2, or 3)"

switch ($choice) {
    "1" {
        Write-Host ""
        Write-Host "Starting web browser authentication..." -ForegroundColor Yellow
        Write-Host "A browser window will open. Follow the instructions." -ForegroundColor Gray
        Write-Host ""
        gh auth login -h github.com -p https -w
        
        Write-Host ""
        Write-Host "Checking authentication..." -ForegroundColor Yellow
        gh auth status
    }
    
    "2" {
        Write-Host ""
        Write-Host "Personal Access Token Setup:" -ForegroundColor Yellow
        Write-Host ""
        Write-Host "1. Visit: https://github.com/settings/tokens/new" -ForegroundColor Cyan
        Write-Host "2. Set name: Command-dell Push" -ForegroundColor Gray
        Write-Host "3. Select scopes: Check repo" -ForegroundColor Gray
        Write-Host "4. Generate token and copy it" -ForegroundColor Gray
        Write-Host ""
        
        $token = Read-Host "Paste your token here"
        
        Write-Host ""
        Write-Host "Authenticating..." -ForegroundColor Yellow
        $token | gh auth login --with-token
        
        Write-Host ""
        Write-Host "Authentication complete!" -ForegroundColor Green
        Write-Host ""
        Write-Host "Verifying..." -ForegroundColor Yellow
        gh auth status
    }
    
    "3" {
        Write-Host ""
        Write-Host "Current authentication status:" -ForegroundColor Yellow
        Write-Host ""
        gh auth status
    }
    
    default {
        Write-Host ""
        Write-Host "Invalid choice. Please run the script again." -ForegroundColor Red
        Write-Host ""
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
