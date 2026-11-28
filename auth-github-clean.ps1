# Quick GitHub Authentication Helper

Write-Host ""
Write-Host "========================================"
Write-Host "  GitHub Authentication Helper"
Write-Host "========================================"
Write-Host ""

Write-Host "Choose your authentication method:"
Write-Host ""
Write-Host "  1. Web Browser Login (easiest)"
Write-Host "  2. Personal Access Token"
Write-Host "  3. Check current status"
Write-Host ""

$choice = Read-Host "Enter choice (1, 2, or 3)"

switch ($choice) {
    "1" {
        Write-Host ""
        Write-Host "Starting web browser authentication..."
        Write-Host "A browser window will open. Follow the instructions."
        Write-Host ""
        gh auth login -h github.com -p https -w
        
        Write-Host ""
        Write-Host "Checking authentication..."
        gh auth status
    }
    
    "2" {
        Write-Host ""
        Write-Host "Personal Access Token Setup:"
        Write-Host ""
        Write-Host "1. Visit: https://github.com/settings/tokens/new"
        Write-Host "2. Set name: Command-dell Push"
        Write-Host "3. Select scopes: Check repo"
        Write-Host "4. Generate token and copy it"
        Write-Host ""
        
        $token = Read-Host "Paste your token here"
        
        Write-Host ""
        Write-Host "Authenticating..."
        $token | gh auth login --with-token
        
        Write-Host ""
        Write-Host "Authentication complete!"
        Write-Host ""
        Write-Host "Verifying..."
        gh auth status
    }
    
    "3" {
        Write-Host ""
        Write-Host "Current authentication status:"
        Write-Host ""
        gh auth status
    }
    
    default {
        Write-Host ""
        Write-Host "Invalid choice. Please run the script again."
        Write-Host ""
    }
}

Write-Host ""
Write-Host "========================================"
Write-Host ""
