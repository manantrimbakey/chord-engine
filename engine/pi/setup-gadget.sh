#!/bin/sh
# Makes a Pi Zero 2 W or Pi 4 appear as a USB MIDI device. Run with sudo, then reboot.
set -e
CONFIG=/boot/firmware/config.txt
if ! grep -q '^dtoverlay=dwc2,dr_mode=peripheral' "$CONFIG"; then
    printf '\n[all]\ndtoverlay=dwc2,dr_mode=peripheral\n' >> "$CONFIG"
fi
printf 'dwc2\ng_midi\n' > /etc/modules-load.d/midi-gadget.conf
echo "Done. Reboot to apply."
