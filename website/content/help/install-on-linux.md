---
title: Install on Linux
about: A .deb for Ubuntu and Debian, an AppImage for the rest.
group: Start here
order: 3
---
You need Ubuntu 24.04, Debian 13, Fedora 40 or newer, and PulseAudio or ALSA for the microphone. The app needs an X11 session: see [X11 or Wayland](#x11-or-wayland) below.

## Ubuntu and Debian

Download the `.deb` from the [download page](/download), open a terminal in that folder, and run:

`sudo apt install ./Whisprtypr_*.deb`

## Other systems

Download the AppImage, then make it runnable and start it:

- `chmod +x Whisprtypr_*.AppImage`
- `./Whisprtypr_*.AppImage`

## X11 or Wayland

The shortcut and the typing go through X11. In a Wayland session the key may not be noticed while another window is in front.

1. To see which one you have, run `echo $XDG_SESSION_TYPE`.
2. On Ubuntu 24.04, choose your name on the login screen, open the cog in the corner, and pick **Ubuntu on Xorg**.

The newest Ubuntu and Fedora with GNOME have no X11 session any more. There you can use [voice typing in the browser](/voice-typing-online) until we support Wayland.

## It doesn't start

An error that names `GLIBC_2.39` means the system is too old for this version. Ubuntu 22.04 is one of those.
