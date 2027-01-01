param(
    [Parameter(Mandatory)][int]$AppId,
    [Parameter(Mandatory)][string]$Label,
    [int]$Seconds = 60, [switch]$Native
)
$ErrorActionPreference = 'Stop'
$root = Get-Process -Id $AppId
$start = $root.StartTime
$timer = [Diagnostics.Stopwatch]::StartNew()
$data = [Collections.Generic.List[object]]::new()
$details = [Collections.Generic.List[object]]::new()
do {
    $all = @(Get-CimInstance Win32_PerfRawData_PerfProc_Process -Property Name,IDProcess,CreatingProcessID,PrivateBytes,WorkingSetPrivate,WorkingSet)
    if ((Get-Process -Id $AppId).StartTime -ne $start) { throw 'Process changed' }
    $ids = @($AppId)
    do {
        $children = @($all | Where-Object { $_.CreatingProcessID -in $ids -and $_.IDProcess -notin $ids } | ForEach-Object IDProcess)
        $ids += $children
    } while ($children.Count)
    $rows = @($all | Where-Object { $_.IDProcess -in $ids })
    if ($rows.Count -lt 1 -or (!$Native -and $rows.Count -lt 2)) { throw 'No WebView2 children found. Check for a shared browser process.' }
    $elapsed = [math]::Round($timer.Elapsed.TotalSeconds,2)
    foreach ($row in $rows) {
        $details.Add([pscustomobject]@{
            Seconds=$elapsed; ID=$row.IDProcess; Parent=$row.CreatingProcessID; Name=$row.Name
            PrivateBytes=$row.PrivateBytes; PrivateResidentBytes=$row.WorkingSetPrivate
        })
    }
    $data.Add([pscustomobject]@{
        Seconds=$elapsed; Count=$rows.Count
        CommitMB=($rows | Measure-Object PrivateBytes -Sum).Sum / 1e6
        ResidentMB=($rows | Measure-Object WorkingSetPrivate -Sum).Sum / 1e6
        HostCommitMB=($rows | Where-Object IDProcess -eq $AppId).PrivateBytes / 1e6
        HostResidentMB=($rows | Where-Object IDProcess -eq $AppId).WorkingSetPrivate / 1e6
    })
    if ($elapsed -ge $Seconds) {break}
    Start-Sleep -Milliseconds 1800
} while ($true)
$data | Export-Csv "$PSScriptRoot/$Label.csv"
$details | Export-Csv "$PSScriptRoot/$Label-processes.csv"
"Elapsed $elapsed seconds"
$data | Measure-Object Count,CommitMB,ResidentMB,HostCommitMB,HostResidentMB -Minimum -Maximum -Average | Format-Table Property,Count,Minimum,Average,Maximum
