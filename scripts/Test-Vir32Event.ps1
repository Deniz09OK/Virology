$ErrorActionPreference = 'Stop'
$file = [IO.Path]::GetTempFileName()
$audit = Join-Path $PSScriptRoot 'Read-Vir32Event.ps1'
function New-Vir32Sample($provider, $id, $field, $value) {
    @"
<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event">
<System><Provider Name="Microsoft-Windows-$provider"/><EventID Qualifiers="0">$id</EventID>
<Computer>lab</Computer><EventRecordID>42</EventRecordID></System>
<EventData><Data Name="$field">$value</Data></EventData></Event>
"@
}
try {
    $samples = @(
        New-Vir32Sample Security-Auditing 4698 TaskName '\Lab\OneDriveUpdaterService'
        New-Vir32Sample Sysmon 11 TargetFilename 'C:\Lab\onedriveupdaterservice.EXE'
        New-Vir32Sample Sysmon 13 TargetObject 'HKU\Lab\Software\Microsoft\Windows\CurrentVersion\Run\OneDriveUpdaterService'
        New-Vir32Sample Sysmon 11 TargetFilename 'C:\Lab\OneDriveUpdaterService.exe.bak'
        New-Vir32Sample Security-Auditing 4698 TaskName '\OtherOneDriveUpdaterService'
        New-Vir32Sample Sysmon 13 TargetObject 'HKU\Lab\Other\OneDriveUpdaterService'
        New-Vir32Sample Other 11 TargetFilename 'C:\Lab\OneDriveUpdaterService.exe'
    )
    Set-Content -LiteralPath $file -Encoding UTF8 -Value "<Events>$($samples -join '')</Events>"
    $rows = @(& $audit -Path $file)
    if ($rows.Count -ne 6) { throw "Unexpected row count $($rows.Count)" }
    for ($i = 0; $i -lt 6; $i++) {
        if ($rows[$i].IndicatorMatch -ne ($i -lt 3) -or $rows[$i].RecordId -ne '42') { throw "Row $i" }
    }
    $missing = New-Vir32Sample Sysmon 11 Other 'x'
    foreach ($invalid in @($missing, '<Events/>', '<Event>', '<!DOCTYPE Event><Event/>')) {
        Set-Content -LiteralPath $file -Encoding UTF8 -Value $invalid
        $failed = $false
        try { & $audit -Path $file } catch { $failed = $true }
        if (!$failed) { throw "Accepted invalid sample $invalid" }
    }
    'PASS: 3 matches, 3 negatives, 1 unrelated provider, 4 rejected inputs'
} finally {
    [IO.File]::Delete($file)
}
