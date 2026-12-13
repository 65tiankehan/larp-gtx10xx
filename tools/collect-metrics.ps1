param([string]$Log,[string]$Out,[int]$Seconds=300)
$sw=[Diagnostics.Stopwatch]::StartNew()
"t,fps,ms,prep_ms,copies_ms,gpu_ms,draws,pipelines_asked,pipelines_made,waits,refusals,in_use_mb,budget_mb,mesh_direct,mesh_indirect" |
  Out-File -FilePath $Out -Encoding UTF8
while($sw.Elapsed.TotalSeconds -lt $Seconds){
  Start-Sleep -Seconds 2
  $t=[int]$sw.Elapsed.TotalSeconds
  $tail=Get-Content $Log -Tail 80 -EA 0
  $fps=($tail | Select-String -Pattern '(\d+\.\d+) fps, ([\d.]+) ms/frame' | Select-Object -Last 1)
  $f = if($fps){ $fps.Matches[0].Groups[1].Value } else { '' }
  $ms = if($fps){ $fps.Matches[0].Groups[2].Value } else { '' }
  $prep = if($tail -match 'ms preparing: copies'){ ([regex]::Match(($tail -join "`n"),'([\d.]+) ms preparing: copies ([\d.]+) ms').Groups[1].Value) } else { '' }
  $cop  = if($tail -match 'ms preparing: copies'){ ([regex]::Match(($tail -join "`n"),'([\d.]+) ms preparing: copies ([\d.]+) ms').Groups[2].Value) } else { '' }
  $gpu  = ([regex]::Match(($tail -join "`n"),'([\d.]+) ms on the GPU')).Groups[1].Value
  $dr   = ([regex]::Match(($tail -join "`n"),'(\d+) draws/frame')).Groups[1].Value
  $pa   = ([regex]::Match(($tail -join "`n"),'pipelines asked (\d+)')).Groups[1].Value
  $pm   = ([regex]::Match(($tail -join "`n"),'asked \d+, (\d+) made')).Groups[1].Value
  $wt   = ([regex]::Match(($tail -join "`n"),'(\d+) waits for one ended')).Groups[1].Value
  $rf   = ([regex]::Match(($tail -join "`n"),'(\d+) refusals of')).Groups[1].Value
  $iu   = ([regex]::Match(($tail -join "`n"),"in use (\d+) MB of a budget of (\d+) MB")).Groups[1].Value
  $bu   = ([regex]::Match(($tail -join "`n"),"in use (\d+) MB of a budget of (\d+) MB")).Groups[2].Value
  $md   = ([regex]::Match(($tail -join "`n"),'direct=(\d+)')).Groups[1].Value
  $mi   = ([regex]::Match(($tail -join "`n"),'indirect=(\d+)')).Groups[1].Value
  "$t,$f,$ms,$prep,$cop,$gpu,$dr,$pa,$pm,$wt,$rf,$iu,$bu,$md,$mi" | Out-File -FilePath $Out -Append -Encoding UTF8
}
