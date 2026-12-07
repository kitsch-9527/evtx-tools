# Compare end-to-end CSV export on the same offline log. Run in English PowerShell 7.
param(
    [Parameter(Mandatory)][string]$Log,
    [Parameter(Mandatory)][string]$MessageDb,
    [string]$Cli = '.\target\release\evtx-tools.exe',
    [ValidateRange(3, 99)][int]$Rounds = 7
)
$ErrorActionPreference = 'Stop'
$Log = (Resolve-Path -LiteralPath $Log).Path
$MessageDb = (Resolve-Path -LiteralPath $MessageDb).Path
$Cli = (Resolve-Path -LiteralPath $Cli).Path
$dir = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid()))
$native = Join-Path $dir native.csv
$rust = Join-Path $dir rust.csv
function Export-Native {
    Get-WinEvent -Path $Log -Oldest -ErrorAction Stop |
        Select-Object RecordId, Id, ProviderName, Message, @{n="LocalTime";e={$_.TimeCreated.ToString("yyyy-MM-dd HH:mm:ss.ffffff")}} |
        Export-Csv -LiteralPath $native -NoTypeInformation -Encoding utf8
}
function Export-Rust {
    & $Cli parse $Log --msg-db $MessageDb --lang en-US --threads 4 --format csv -o $rust 2>$null
    if ($LASTEXITCODE -ne 0) { throw "evtx-tools exited with $LASTEXITCODE" }
}
try {
    Export-Native
    Export-Rust
    $left = @(Import-Csv -LiteralPath $native)
    $right = @(Import-Csv -LiteralPath $rust)
    if (!$left.Count -or $left.Count -ne $right.Count) { throw 'Record count mismatch or empty input' }
    $equal = 0
    $equalIds = 0
    for ($i = 0; $i -lt $left.Count; $i++) {
        $a = $left[$i]
        $b = $right[$i]
        if ($a.RecordId -eq $b.event_record_id) { $equalIds++ }
        if ($a.LocalTime -ne $b.event_time -or $a.Id -ne $b.event_id -or $a.ProviderName -cne $b.provider_name) {
            throw "Record mismatch at row ${i}: $($a.LocalTime)/$($a.Id)/$($a.ProviderName) vs $($b.event_time)/$($b.event_id)/$($b.provider_name)"
        }
        if ($a.Message -and $a.Message.TrimEnd() -ceq $b.message.TrimEnd()) { $equal++ }
    }
    $nativeMs = @()
    $rustMs = @()
    for ($i = 0; $i -lt $Rounds; $i++) {
        if ($i % 2 -eq 0) {
            $nativeMs += (Measure-Command { Export-Native }).TotalMilliseconds
            $rustMs += (Measure-Command { Export-Rust }).TotalMilliseconds
        } else {
            $rustMs += (Measure-Command { Export-Rust }).TotalMilliseconds
            $nativeMs += (Measure-Command { Export-Native }).TotalMilliseconds
        }
    }
    [ordered]@{
        records = $left.Count; matching_record_ids = $equalIds; matching_messages = $equal; rounds = $Rounds
        native_ms = $nativeMs; rust_ms = $rustMs; native_bytes = (Get-Item $native).Length
        rust_bytes = (Get-Item $rust).Length; log_sha256 = (Get-FileHash $Log).Hash
        os = [Environment]::OSVersion.VersionString; powershell = $PSVersionTable.PSVersion.ToString()
        logical_processors = [Environment]::ProcessorCount
    } | ConvertTo-Json -Compress
} finally {
    Remove-Item -LiteralPath $dir.FullName -Recurse -Force
}
