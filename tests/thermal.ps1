# Isolated QA monitor only. Never send a broadcast or alter system counters.
param([switch]$RequireStandard)
$ErrorActionPreference='Stop'
$previous=$env:MWL_ZONE_TEST
try {
    foreach($mode in 1,2) {
        $env:MWL_ZONE_TEST=[string]$mode
        $line=& "$PSScriptRoot\passive.ps1" -Seconds 10 | Where-Object {$_ -match '^switches='}
        if(!$line -or $line -notmatch 'power_events=1 '){throw 'Window power events were not coalesced'}
        if($mode -eq 1 -and $line -match 'sensor=2 ' -and $line -match 'zones=[1-9]') {
            'PASS standard Windows thermal counter and isolated power event'
        } elseif($line -match 'sensor=0 ' -and $line -match 'zones=0 ' -and $line -match 'max_deci_c=0 ') {
            if($mode -eq 1 -and $RequireStandard){throw 'No standard Windows temperature reading'}
            "PASS no fabricated reading in scenario $mode"
        } else {throw "Unexpected temperature source in scenario $mode"}
    }
} finally {$env:MWL_ZONE_TEST=$previous}
