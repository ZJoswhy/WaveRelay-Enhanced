param([switch]$CurrentSession)
$adb = Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'WaveRelay\tools\platform-tools-37.0.1\adb.exe'
$exe = Join-Path $PSScriptRoot 'waverelay.exe'
function Set-RelayLevel([string]$DeviceId) {
    $servers = @(& $adb -s $DeviceId shell -n ps -A -o PID,ARGS | Where-Object { $_ -match '^\s*\d+\s+app_process / com\.genymobile\.scrcpy\.Server .*video=false audio=true control=false audio_source=output ' })
    if ($servers.Count -ne 1) { Write-Warning 'No se identifico una sola sesion de WaveRelay.'; return }
    $serverId = $servers[0].Trim().Split(' ')[0]
    $remote = '/data/local/tmp/waverelay-' + [guid]::NewGuid().ToString('N') + '.dex'
    & $adb -s $DeviceId push (Join-Path $PSScriptRoot 'RelayVolume.dex') $remote | Out-Null
    if ($LASTEXITCODE) { Write-Warning 'No se pudo enviar el controlador de volumen.'; return }
    $command = 'CLASSPATH={0} nohup app_process / RelayVolume {1} </dev/null >{0}.log 2>&1 & child=$!; for i in 1 2 3 4 5 6 7 8 9 10; do sleep 0.5; grep -q READY {0}.log && break; done; cat {0}.log; rm -f {0} {0}.log' -f $remote,$serverId
    $result = & $adb -s $DeviceId shell -n $command
    if ($result -contains 'READY') { Write-Host 'Audio multimedia al 100%. Usa el mezclador de Windows.' }
    else { Write-Warning 'No se confirmo el volumen fijo. Revisa el nivel del celular.' }
}
if ($CurrentSession) {
    $id = & $adb get-serialno
    if ($LASTEXITCODE -eq 0) { Set-RelayLevel $id }
    return
}
Write-Host 'Se usara el volumen maximo de la salida de WaveRelay. Ajusta el mezclador de Windows.'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$p = New-Object System.Diagnostics.Process
$p.StartInfo.FileName = $exe
$p.StartInfo.Arguments = 'play --lang en --buffer-ms 100 --volume 100'
$p.StartInfo.UseShellExecute = $false
$p.StartInfo.RedirectStandardInput = $true
$p.StartInfo.RedirectStandardError = $true
$p.StartInfo.StandardErrorEncoding = [Text.Encoding]::UTF8
$p.StartInfo.EnvironmentVariables['WAVERELAY_KEYS'] = '1'
if (!$p.Start()) { throw 'No se pudo iniciar WaveRelay' }
$multi = $false
$typed = ''
try {
    $pending = $p.StandardError.ReadLineAsync()
    while ($true) {
        if ($pending.Wait(30)) {
            $line = $pending.Result
            if ($null -eq $line) { break }
            Write-Host $line
            if ($line -match 'Pulsa el n') { $multi = $false; $typed = '' }
            if ($line -match 'Enter = fijar') { $multi = $true; $typed = '' }
            if ($line -match '^Relaying Android audio from (\S+)\. Press Ctrl\+C to stop\.') {
                Set-RelayLevel $Matches[1]
                Write-Host 'Selector listo. Pulsa L para ver las salidas.' -ForegroundColor Cyan
            }
            $pending = $p.StandardError.ReadLineAsync()
            continue
        }
        if ($p.HasExited) { continue }
        while ([Console]::KeyAvailable) {
            $key = [Console]::ReadKey($true)
            $c = [string]$key.KeyChar
            if ($multi -and $c -match '^[0-9]$') {
                $typed += $c
                Write-Host -NoNewline $c
                continue
            }
            if ($key.Key -eq 'Backspace' -and $typed.Length) {
                $typed = $typed.Substring(0,$typed.Length-1)
                [Console]::Write([char]8 + ' ' + [char]8)
                continue
            }
            if ($key.Key -eq 'Enter' -and $typed.Length) { $c = $typed }
            elseif ($c -notmatch '^[0-9lLaA]$') { continue }
            $typed = ''
            Write-Host "Seleccion > $c" -ForegroundColor Cyan
            $p.StandardInput.WriteLine($c)
            $p.StandardInput.Flush()
        }
    }
} finally {
    $p.StandardInput.Close()
    if (!$p.WaitForExit(2500)) { $p.Kill() }
    $p.Dispose()
}
