#!/bin/bash
# seed.sh: the generated Steam library and an Impulse started before, in the Proton prefix; the overlay's DLL beside the executable.
. "$(dirname "$(readlink -f "$0")")/env.sh"
[ -d $WINEPREFIX/drive_c/steam ] || cp -r "${SEEDED:-$HOME/.wine-impulse}/drive_c/steam" $WINEPREFIX/drive_c/steam
cp $SP/standin.exe $WINEPREFIX/drive_c/steam/steamapps/common/Game0/game.exe
data=$WINEPREFIX/drive_c/users/steamuser/AppData/Local/Impulse; mkdir -p $data
$Q/pw.sh reg add 'HKCU\Software\Valve\Steam' /v SteamPath /t REG_SZ /d 'C:\steam' /f
ls $data
