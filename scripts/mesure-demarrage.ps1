<#
.SYNOPSIS
  Mesure le temps de démarrage et la mémoire de Nacre (Windows).

.DESCRIPTION
  Démarrage : lance l'app N fois avec NACRE_BENCH_STARTUP=1. L'app écrit
  NACRE_READY_MS=<ms> quand l'interface est peinte, puis quitte.
  On note deux temps :
    - externe : du lancement du processus jusqu'à la ligne reçue (ce que voit
      l'utilisateur, hors temps de chargement de l'exe par Windows : inclus) ;
    - interne : du début de `main` Rust jusqu'à la peinture.

  Mémoire (-Memoire) : lance l'app normalement, attend, puis additionne la
  « mémoire privée » (Working Set - Private) du processus Nacre et de tous
  ses descendants (processus WebView2). Voir docs/PERFORMANCE.md §5.

.EXAMPLE
  ./scripts/mesure-demarrage.ps1 -Runs 20
  ./scripts/mesure-demarrage.ps1 -Memoire -AttenteSecondes 60
#>
param(
    [int]$Runs = 20,
    [string]$Exe = "$PSScriptRoot\..\target\release\nacre-desktop.exe",
    [switch]$Memoire,
    [int]$AttenteSecondes = 60
)

$ErrorActionPreference = 'Stop'
$Exe = (Resolve-Path $Exe).Path

function Get-Stats([double[]]$Values) {
    $sorted = $Values | Sort-Object
    $n = $sorted.Count
    [pscustomobject]@{
        min     = [math]::Round($sorted[0], 1)
        mediane = [math]::Round($sorted[[math]::Floor(($n - 1) / 2)], 1)
        p95     = [math]::Round($sorted[[math]::Min($n - 1, [math]::Ceiling(0.95 * $n) - 1)], 1)
        max     = [math]::Round($sorted[$n - 1], 1)
    }
}

function Get-Descendants([int]$RootId) {
    $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId, Name
    $ids = [System.Collections.Generic.List[int]]::new()
    $ids.Add($RootId)
    $i = 0
    while ($i -lt $ids.Count) {
        $parent = $ids[$i]
        $all | Where-Object { $_.ParentProcessId -eq $parent } | ForEach-Object { $ids.Add([int]$_.ProcessId) }
        $i++
    }
    $ids
}

if ($Memoire) {
    $p = Start-Process -FilePath $Exe -PassThru
    Write-Host "Attente de $AttenteSecondes s sans action..."
    Start-Sleep -Seconds $AttenteSecondes
    $ids = Get-Descendants $p.Id
    $perf = Get-CimInstance Win32_PerfFormattedData_PerfProc_Process |
        Where-Object { $ids -contains [int]$_.IDProcess }
    $rows = $perf | ForEach-Object {
        [pscustomobject]@{ Nom = $_.Name; PID = $_.IDProcess; PriveMo = [math]::Round($_.WorkingSetPrivate / 1MB, 1) }
    }
    $rows | Sort-Object PriveMo -Descending | Format-Table -AutoSize
    $total = ($rows | Measure-Object PriveMo -Sum).Sum
    Write-Host ("TOTAL mémoire privée : {0:N1} Mo ({1} processus)" -f $total, $rows.Count)
    $ids | ForEach-Object { Stop-Process -Id $_ -Force -ErrorAction SilentlyContinue }
    return
}

$externes = [System.Collections.Generic.List[double]]::new()
$internes = [System.Collections.Generic.List[double]]::new()
$etapes = @{}

for ($run = 1; $run -le $Runs; $run++) {
    $psi = [System.Diagnostics.ProcessStartInfo]::new($Exe)
    $psi.UseShellExecute = $false
    $psi.RedirectStandardOutput = $true
    $psi.Environment['NACRE_BENCH_STARTUP'] = '1'

    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = [System.Diagnostics.Process]::Start($psi)
    # Lit les étapes intermédiaires (NACRE_MARK) jusqu'à la ligne finale.
    $marks = @{}
    while ($null -ne ($line = $proc.StandardOutput.ReadLine())) {
        if ($line -match '^NACRE_MARK (\w+)=([\d.]+)') {
            $marks[$Matches[1]] = [double]::Parse($Matches[2], [cultureinfo]::InvariantCulture)
            continue
        }
        break
    }
    $sw.Stop()
    foreach ($k in $marks.Keys) {
        if (-not $etapes.ContainsKey($k)) { $etapes[$k] = [System.Collections.Generic.List[double]]::new() }
        $etapes[$k].Add($marks[$k])
    }

    if (-not $proc.WaitForExit(10000)) { $proc.Kill(); throw "run $run : l'app n'a pas quitté" }
    if ($line -notmatch '^NACRE_READY_MS=([\d.]+)') { throw "run $run : sortie inattendue '$line'" }

    $externes.Add($sw.Elapsed.TotalMilliseconds)
    $internes.Add([double]::Parse($Matches[1], [cultureinfo]::InvariantCulture))
    Write-Host ("run {0,2} : externe {1,6:N1} ms | interne {2,6:N1} ms" -f $run, $externes[$run - 1], $internes[$run - 1])
}

Write-Host "`nRésumé ($Runs lancements, le 1er est le plus « froid ») :"
$e =Get-Stats $externes; $i = Get-Stats $internes
@(
    [pscustomobject]@{ mesure = 'externe (lancement -> pixels)'; min = $e.min; mediane = $e.mediane; p95 = $e.p95; max = $e.max }
    [pscustomobject]@{ mesure = 'interne (main Rust -> pixels)'; min = $i.min; mediane = $i.mediane; p95 = $i.p95; max = $i.max }
) | Format-Table -AutoSize

Write-Host "Etapes intermediaires (ms depuis le debut de main) :"
$etapes.Keys | ForEach-Object {
    $s = Get-Stats $etapes[$_]
    [pscustomobject]@{ etape = $_; min = $s.min; mediane = $s.mediane; p95 = $s.p95 }
} | Sort-Object mediane | Format-Table -AutoSize
