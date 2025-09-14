resim reset
$command_output=resim new-account
$env:account=$command_output | Where-Object { $_ -match "Account component address:" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
$env:owner_badge=$command_output | Where-Object { $_ -match "Owner badge:" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
$command_output=resim new-account
$env:account2=$command_output | Where-Object { $_ -match "Account component address:" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }

$command_output=resim publish .
$env:package=$command_output | Where-Object { $_ -match "New Package:" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }

# create dex organizer
$command_output=resim run .\manifests\create_dex_organizer.rtm
$env:dex_organizer_component=$command_output | Where-Object { $_ -match "component:" -And $_ -NotMatch "Address" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }

# create treasury
$command_output=resim run .\manifests\create_treasury.rtm
$env:treasury_component=$command_output | Where-Object { $_ -match "component:" -And $_ -NotMatch "Address" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }


