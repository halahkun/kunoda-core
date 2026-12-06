
Debian
====================
This directory contains files used to package kunodad/kunoda-qt
for Debian-based Linux systems. If you compile kunodad/kunoda-qt yourself, there are some useful files here.

## kunoda: URI support ##


kunoda-qt.desktop  (Gnome / Open Desktop)
To install:

	sudo desktop-file-install kunoda-qt.desktop
	sudo update-desktop-database

If you build yourself, you will either need to modify the paths in
the .desktop file or copy or symlink your kunoda-qt binary to `/usr/bin`
and the `../../share/pixmaps/kunoda128.png` to `/usr/share/pixmaps`

kunoda-qt.protocol (KDE)

