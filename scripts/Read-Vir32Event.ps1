[CmdletBinding()]
param([Parameter(Mandatory)][string]$Path)

$ErrorActionPreference = 'Stop'
$file = Get-Item -LiteralPath $Path
$settings = [System.Xml.XmlReaderSettings]::new()
$settings.DtdProcessing = 'Prohibit'
$settings.XmlResolver = $null
$settings.MaxCharactersInDocument = 33554432
$reader = [System.Xml.XmlReader]::Create($file.FullName, $settings)
try {
    $document = [xml]::new()
    $document.XmlResolver = $null
    $document.Load($reader)
} finally {
    $reader.Dispose()
}

$events = $document.SelectNodes("/*[local-name()='Event'] | /*[local-name()='Events']/*[local-name()='Event']")
if (!$events.Count) { throw 'Expected Windows Event or Events XML.' }
$reviewed = 0
foreach ($event in $events) {
    $system = $event.System
    if (!$system.Provider.Name -or !$system.EventID) { throw 'Missing provider or event ID.' }
    $data = @{}
    foreach ($node in $event.EventData.Data) {
        if ($node.Name) { $data[$node.Name] = $node.InnerText }
    }
    $id = $system.SelectSingleNode("*[local-name()='EventID']").InnerText
    $key = "$($system.Provider.Name)/$id"
    switch ($key) {
        'Microsoft-Windows-Security-Auditing/4698' {
            $field = 'TaskName'
            $pattern = '(^|\\)OneDriveUpdaterService$'
        }
        'Microsoft-Windows-Sysmon/11' {
            $field = 'TargetFilename'
            $pattern = '(^|\\)OneDriveUpdaterService\.exe$'
        }
        'Microsoft-Windows-Sysmon/13' {
            $field = 'TargetObject'
            $pattern = '\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\\OneDriveUpdaterService$'
        }
        default { $field = $null }
    }
    if (!$field) { continue }
    if ([string]::IsNullOrWhiteSpace($data[$field])) { throw "Missing $field for $key." }
    $reviewed++
    [pscustomobject]@{
        Computer = $system.Computer
        TimeUtc = $system.TimeCreated.SystemTime
        RecordId = $system.EventRecordID
        Source = $key
        Field = $field
        Value = $data[$field]
        IndicatorMatch = $data[$field] -match $pattern
    }
}
if (!$reviewed) { throw 'No supported events in export.' }
