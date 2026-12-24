param(
    [int[]]$TabCounts = @(1, 10, 30),
    [int]$IdleSeconds = 60,
    [string]$NexoraExe = (Join-Path $PSScriptRoot '..\target\release\nexora.exe'),
    [string]$ChromeExe,
    [string]$EdgeExe,
    [string[]]$BrowserNames = @('Nexora', 'Chrome', 'Edge')
)

$ErrorActionPreference = 'Stop'
$TabCounts = @($TabCounts | Sort-Object -Unique)
if ($TabCounts.Count -eq 0 -or $TabCounts[0] -lt 1 -or $IdleSeconds -lt 1) {
    throw 'TabCounts and IdleSeconds must be positive.'
}

if (-not $ChromeExe) {
    $ChromeExe = @(
        (Join-Path $env:ProgramFiles 'Google\Chrome\Application\chrome.exe'),
        (Join-Path ${env:ProgramFiles(x86)} 'Google\Chrome\Application\chrome.exe')
    ) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
}
if (-not $EdgeExe) {
    $EdgeExe = @(
        (Join-Path $env:ProgramFiles 'Microsoft\Edge\Application\msedge.exe'),
        (Join-Path ${env:ProgramFiles(x86)} 'Microsoft\Edge\Application\msedge.exe')
    ) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
}

$targets = @(
    [pscustomobject]@{ Name = 'Nexora'; Kind = 'Nexora'; Path = (Resolve-Path -LiteralPath $NexoraExe).Path },
    [pscustomobject]@{ Name = 'Chrome'; Kind = 'Chromium'; Path = (Resolve-Path -LiteralPath $ChromeExe).Path },
    [pscustomobject]@{ Name = 'Edge'; Kind = 'Chromium'; Path = (Resolve-Path -LiteralPath $EdgeExe).Path }
)
$targets = @($targets | Where-Object { $BrowserNames -contains $_.Name })
if ($targets.Count -eq 0) {
    throw 'BrowserNames did not match a supported browser.'
}

Add-Type -TypeDefinition @'
using System;
using System.Net;
using System.Net.Sockets;
using System.Text;
using System.Threading;

public sealed class NexoraBenchmarkServer : IDisposable
{
    private readonly TcpListener listener;
    private readonly Thread thread;
    private readonly string url;
    private volatile bool running;
    private int pageRequestCount;
    private static readonly byte[] page = Encoding.UTF8.GetBytes("Nexora benchmark local static page.");
    public string Url { get { return url; } }
    public int PageRequestCount { get { return Interlocked.CompareExchange(ref pageRequestCount, 0, 0); } }

    public NexoraBenchmarkServer()
    {
        listener = new TcpListener(IPAddress.Loopback, 0);
        listener.Start();
        int port = ((IPEndPoint)listener.LocalEndpoint).Port;
        url = "http://127.0.0.1:" + port + "/";
        running = true;
        thread = new Thread(Serve) { IsBackground = true };
        thread.Start();
    }

    public void ResetPageRequestCount()
    {
        Interlocked.Exchange(ref pageRequestCount, 0);
    }

    private void Serve()
    {
        while (running)
        {
            TcpClient client;
            try
            {
                client = listener.AcceptTcpClient();
            }
            catch
            {
                break;
            }
            ThreadPool.QueueUserWorkItem(_ => Respond(client));
        }
    }

    private void Respond(TcpClient client)
    {
        try
        {
            using (client)
            using (NetworkStream stream = client.GetStream())
            {
                byte[] request = new byte[2048];
                int count = stream.Read(request, 0, request.Length);
                string text = Encoding.ASCII.GetString(request, 0, count);
                bool icon = text.StartsWith("GET /favicon.ico ", StringComparison.Ordinal);
                if (!icon)
                    Interlocked.Increment(ref pageRequestCount);
                byte[] body = icon ? Array.Empty<byte>() : page;
                string status = icon ? "204 No Content" : "200 OK";
                string headers = "HTTP/1.1 " + status + "\r\nContent-Type: text/plain; charset=utf-8\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: " + body.Length + "\r\n\r\n";
                byte[] prefix = Encoding.ASCII.GetBytes(headers);
                stream.Write(prefix, 0, prefix.Length);
                if (body.Length > 0)
                    stream.Write(body, 0, body.Length);
            }
        }
        catch
        {
        }
    }

    public void Dispose()
    {
        running = false;
        listener.Stop();
        thread.Join(2000);
    }
}


'@

function Get-TreeIds([int]$RootId) {
    $processes = @(Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId)
    $ids = [System.Collections.Generic.HashSet[int]]::new()
    [void]$ids.Add($RootId)
    $changed = $true
    while ($changed) {
        $changed = $false
        foreach ($process in $processes) {
            if ($ids.Contains([int]$process.ParentProcessId) -and $ids.Add([int]$process.ProcessId)) {
                $changed = $true
            }
        }
    }
    return @($ids)
}

function Wait-WindowReady([System.Diagnostics.Process]$Process, [System.Diagnostics.Stopwatch]$Watch) {
    while ($Watch.Elapsed.TotalSeconds -lt 60) {
        try {
            $Process.Refresh()
            if ($Process.MainWindowHandle -ne [IntPtr]::Zero -and $Process.Responding) {
                return $Watch.Elapsed.TotalMilliseconds
            }
        }
        catch {
        }
        Start-Sleep -Milliseconds 50
    }
    throw "No responsive top-level window appeared for process $($Process.Id)."
}

function Start-Target($Target, [string]$Profile, [string]$Url) {
    if ($Target.Kind -eq 'Nexora') {
        $oldDataDir = [Environment]::GetEnvironmentVariable('NEXORA_DATA_DIR', 'Process')
        [Environment]::SetEnvironmentVariable('NEXORA_DATA_DIR', $Profile, 'Process')
        try {
            return [pscustomobject]@{
                Process = (Start-Process -FilePath $Target.Path -ArgumentList @($Url) -PassThru)
                DebugPort = 0
            }
        }
        finally {
            [Environment]::SetEnvironmentVariable('NEXORA_DATA_DIR', $oldDataDir, 'Process')
        }
    }
    $probe = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 0)
    $probe.Start()
    $debugPort = ([System.Net.IPEndPoint]$probe.LocalEndpoint).Port
    $probe.Stop()
    $arguments = @(
        "--user-data-dir=$Profile",
        "--remote-debugging-address=127.0.0.1",
        "--remote-debugging-port=$debugPort",
        '--no-first-run',
        '--no-default-browser-check',
        '--disable-extensions',
        $Url
    )
    return [pscustomobject]@{
        Process = (Start-Process -FilePath $Target.Path -ArgumentList $arguments -PassThru)
        DebugPort = $debugPort
    }
}

function Stop-Target([System.Diagnostics.Process]$Process) {
    if (-not $Process) {
        return
    }
    try {
        $Process.Refresh()
        if ($Process.MainWindowHandle -ne [IntPtr]::Zero) {
            [void]$Process.CloseMainWindow()
        }
    }
    catch {
    }
    Start-Sleep -Milliseconds 700
    try {
        $ids = @(Get-TreeIds $Process.Id)
        foreach ($id in ($ids | Sort-Object -Descending)) {
            Stop-Process -Id $id -Force -ErrorAction SilentlyContinue
        }
    }
    catch {
        Stop-Process -Id $Process.Id -Force -ErrorAction SilentlyContinue
    }
    $Process.Dispose()
}

function Add-Tabs($Shell, $Server, [int]$ProcessId, [string]$Url, [int]$Count) {
    if (-not $Shell.AppActivate($ProcessId)) {
        throw "Could not focus benchmark process $ProcessId."
    }
    Wait-PageRequests $Server 1
    for ($index = 1; $index -lt $Count; $index++) {
        if (-not $Shell.AppActivate($ProcessId)) {
            throw "Could not focus benchmark process $ProcessId."
        }
        $Shell.SendKeys('^t')
        Start-Sleep -Milliseconds 700
        if (-not $Shell.AppActivate($ProcessId)) {
            throw "Could not focus the new Nexora tab."
        }
        $Shell.SendKeys('^l')
        Start-Sleep -Milliseconds 150
        $Shell.SendKeys($Url)
        $Shell.SendKeys('{ENTER}')
        Wait-PageRequests $Server ($index + 1)
    }
    return $Count
}

function Wait-DebugEndpoint([int]$Port) {
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    while ($watch.Elapsed.TotalSeconds -lt 30) {
        try {
            $request = [System.Net.WebRequest]::Create("http://127.0.0.1:$Port/json/version")
            $request.Timeout = 1000
            $response = $request.GetResponse()
            $response.Close()
            return
        }
        catch {
            Start-Sleep -Milliseconds 100
        }
    }
    throw "The isolated browser debug endpoint did not start on port $Port."
}

function Get-DebugPageCount([int]$Port, [string]$Url) {
    $request = [System.Net.WebRequest]::Create("http://127.0.0.1:$Port/json/list")
    $request.Timeout = 3000
    $response = $request.GetResponse()
    try {
        $reader = New-Object System.IO.StreamReader($response.GetResponseStream())
        $items = @((ConvertFrom-Json $reader.ReadToEnd()))
        $reader.Dispose()
        return @($items | Where-Object { $_.type -eq 'page' -and $_.url -eq $Url }).Count
    }
    finally {
        $response.Close()
    }
}

function Add-DebugTabs($Server, [int]$Port, [string]$Url, [int]$Count) {
    Wait-PageRequests $Server 1
    for ($index = 1; $index -lt $Count; $index++) {
        $encoded = [System.Uri]::EscapeDataString($Url)
        $request = [System.Net.WebRequest]::Create("http://127.0.0.1:$Port/json/new?$encoded")
        $request.Method = 'PUT'
        $request.Timeout = 5000
        $response = $request.GetResponse()
        $response.Close()
        Wait-PageRequests $Server ($index + 1)
    }
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    while ((Get-DebugPageCount $Port $Url) -ne $Count) {
        if ($watch.Elapsed.TotalSeconds -gt 30) {
            throw "The isolated browser opened an unexpected number of tabs."
        }
        Start-Sleep -Milliseconds 100
    }
    return Get-DebugPageCount $Port $Url
}

function Wait-PageRequests($Server, [int]$Count) {
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    while ($Server.PageRequestCount -lt $Count) {
        if ($watch.Elapsed.TotalSeconds -gt 30) {
            throw "Only $($Server.PageRequestCount) of $Count local pages loaded."
        }
        Start-Sleep -Milliseconds 100
    }
}

function Get-CounterMetrics($Samples, [int[]]$TreeIds, [int]$LogicalProcessors) {
    $memory = 0.0
    $cpuSamples = [System.Collections.Generic.List[double]]::new()
    $measureIndex = 0
    $pattern = '\\Process\((?<instance>.*)\)\\(?<counter>ID Process|Working Set - Private|% Processor Time)$'
    foreach ($set in $Samples) {
        $pids = @{}
        foreach ($sample in $set.CounterSamples) {
            if ($sample.Status -ne 0) {
                continue
            }
            $match = [regex]::Match($sample.Path, $pattern, [System.Text.RegularExpressions.RegexOptions]::IgnoreCase)
            if ($match.Success -and $match.Groups['counter'].Value -ieq 'ID Process') {
                $pids[$match.Groups['instance'].Value] = [int]$sample.CookedValue
            }
        }
        $setMemory = 0.0
        $setCpu = 0.0
        foreach ($sample in $set.CounterSamples) {
            if ($sample.Status -ne 0) {
                continue
            }
            $match = [regex]::Match($sample.Path, $pattern, [System.Text.RegularExpressions.RegexOptions]::IgnoreCase)
            if (-not $match.Success) {
                continue
            }
            $instance = $match.Groups['instance'].Value
            if (-not $pids.ContainsKey($instance) -or $TreeIds -notcontains $pids[$instance]) {
                continue
            }
            if ($match.Groups['counter'].Value -ieq 'Working Set - Private') {
                $setMemory += $sample.CookedValue
            }
            if ($match.Groups['counter'].Value -ieq '% Processor Time') {
                $setCpu += $sample.CookedValue
            }
        }
        $memory = $setMemory
        if ($measureIndex -gt 0) {
            $cpuSamples.Add($setCpu / $LogicalProcessors)
        }
        $measureIndex++
    }
    $cpu = if ($cpuSamples.Count -gt 0) {
        ($cpuSamples | Measure-Object -Average).Average
    }
    else {
        0.0
    }
    return [pscustomobject]@{
        PrivateWorkingSetMiB = [Math]::Round($memory / 1MB, 1)
        IdleCpuPercent = [Math]::Round($cpu, 3)
    }
}

$os = Get-CimInstance Win32_OperatingSystem
$computer = Get-CimInstance Win32_ComputerSystem
$processor = Get-CimInstance Win32_Processor | Select-Object -First 1
$server = [NexoraBenchmarkServer]::new()
$root = Join-Path ([System.IO.Path]::GetTempPath()) ('NexoraPerformance-' + [guid]::NewGuid().ToString('N'))
$shell = New-Object -ComObject WScript.Shell
$results = [System.Collections.Generic.List[object]]::new()
New-Item -ItemType Directory -Path $root | Out-Null

try {
    foreach ($target in $targets) {
        $version = [System.Diagnostics.FileVersionInfo]::GetVersionInfo($target.Path).ProductVersion
        foreach ($tabCount in $TabCounts) {
            $profile = Join-Path $root ($target.Name + '-' + $tabCount)
            New-Item -ItemType Directory -Path $profile | Out-Null
            $process = $null
            try {
                $server.ResetPageRequestCount()
                $startupWatch = [System.Diagnostics.Stopwatch]::StartNew()
                $instance = Start-Target $target $profile $server.Url
                $process = $instance.Process
                $startupMs = Wait-WindowReady $process $startupWatch
                if ($target.Kind -eq 'Nexora') {
                    $openedTabs = Add-Tabs $shell $server $process.Id $server.Url $tabCount
                }
                else {
                    Wait-DebugEndpoint $instance.DebugPort
                    $openedTabs = Add-DebugTabs $server $instance.DebugPort $server.Url $tabCount
                }
                if ($target.Kind -eq 'Chromium' -and $openedTabs -ne $tabCount) {
                    throw "Expected $tabCount browser tabs but observed $openedTabs."
                }
                Start-Sleep -Seconds 3
                $treeIds = @(Get-TreeIds $process.Id)
                $counterPath = @(
                    '\Process(*)\ID Process',
                    '\Process(*)\Working Set - Private',
                    '\Process(*)\% Processor Time'
                )
                $samples = @(Get-Counter -Counter $counterPath -SampleInterval 1 -MaxSamples ($IdleSeconds + 1) -ErrorAction SilentlyContinue)
                $treeIds = @(@(Get-TreeIds $process.Id) + $treeIds | Sort-Object -Unique)
                $metrics = Get-CounterMetrics $samples $treeIds ([int]$computer.NumberOfLogicalProcessors)
                $results.Add([pscustomobject]@{
                    Browser = $target.Name
                    Version = $version
                    TabsRequested = $tabCount
                    PageLoadsObserved = $server.PageRequestCount
                    TabCountVerified = ($target.Kind -eq 'Chromium')
                    StartupMs = [Math]::Round($startupMs, 1)
                    PrivateWorkingSetMiB = $metrics.PrivateWorkingSetMiB
                    IdleCpuPercent = $metrics.IdleCpuPercent
                    ProcessCount = $treeIds.Count
                })
                Write-Host ("Measured {0}, {1} tabs." -f $target.Name, $tabCount)
            }
            finally {
                Stop-Target $process
            }
        }
    }
}
finally {
    $server.Dispose()
    if (Test-Path -LiteralPath $root) {
        Remove-Item -LiteralPath $root -Recurse -Force
    }
}

$output = Join-Path (Split-Path -Parent $PSScriptRoot) 'target\performance-baseline.json'
$report = [pscustomobject]@{
    CapturedAt = (Get-Date).ToString('yyyy-MM-dd HH:mm:ss zzz')
    OperatingSystem = $os.Caption
    OperatingSystemVersion = $os.Version
    OperatingSystemBuild = $os.BuildNumber
    Processor = $processor.Name
    LogicalProcessors = $computer.NumberOfLogicalProcessors
    InstalledMemoryMiB = [Math]::Round($computer.TotalPhysicalMemory / 1MB)
    IdleSeconds = $IdleSeconds
    LocalPage = $server.Url
    Results = @($results)
}
$report | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $output -Encoding utf8
$results | Format-Table Browser, Version, TabsRequested, PageLoadsObserved, TabCountVerified, StartupMs, PrivateWorkingSetMiB, IdleCpuPercent, ProcessCount -AutoSize
Write-Host "Raw results: $output"
