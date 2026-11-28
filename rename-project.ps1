# Script to rename Command-dell to Command-dell throughout the project

Write-Host "Renaming project from Command-dell to Command-dell..." -ForegroundColor Cyan

$replacements = @(
    @{ Old = "Command-dell"; New = "Command-dell" }
    @{ Old = "Command-dell"; New = "Command-dell" }
    @{ Old = "Command-dell"; New = "command-dell" }
    @{ Old = "command_dell"; New = "command_dell" }
    @{ Old = "command_dell"; New = "COMMAND_DELL" }
    @{ Old = "commandDell"; New = "commandDell" }
)

$filePatterns = @("*.md", "*.toml", "*.rs", "*.sh", "*.ps1", "*.json", "*.js", "*.ts", "*.py", "*.html")
$excludeDirs = @(".git", ".cargo", "target", "node_modules", "pkg", ".kiro")

$files = Get-ChildItem -Recurse -File -Include $filePatterns | Where-Object {
    $path = $_.FullName
    $exclude = $false
    foreach ($dir in $excludeDirs) {
        if ($path -like "*\$dir\*") {
            $exclude = $true
            break
        }
    }
    -not $exclude
}

$totalFiles = $files.Count
$processedFiles = 0
$modifiedFiles = 0

Write-Host "Found $totalFiles files to process..." -ForegroundColor Yellow

foreach ($file in $files) {
    $processedFiles++
    
    try {
        $content = Get-Content $file.FullName -Raw -ErrorAction Stop
        $originalContent = $content
        
        foreach ($replacement in $replacements) {
            $content = $content -replace [regex]::Escape($replacement.Old), $replacement.New
        }
        
        if ($content -ne $originalContent) {
            Set-Content -Path $file.FullName -Value $content -NoNewline
            $modifiedFiles++
            Write-Host "  Updated: $($file.Name)" -ForegroundColor Green
        }
    }
    catch {
        Write-Host "  Error processing: $($file.Name)" -ForegroundColor Red
    }
    
    if ($processedFiles % 10 -eq 0) {
        Write-Progress -Activity "Renaming project" -Status "$processedFiles of $totalFiles files processed" -PercentComplete (($processedFiles / $totalFiles) * 100)
    }
}

Write-Progress -Activity "Renaming project" -Completed

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Renaming complete!" -ForegroundColor Green
Write-Host "  Processed: $processedFiles files" -ForegroundColor White
Write-Host "  Modified: $modifiedFiles files" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Project renamed from Command-dell to Command-dell" -ForegroundColor Cyan
