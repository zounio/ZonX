# ZonX 1.2 for Windows x64

Download one ZIP from [ZonX 1.2 on GitHub](https://github.com/zounio/ZonX/releases/tag/v1.2). GitHub also generates source archives for developers.

| Installation | File |
| --- | --- |
| New install or older than 1.1.1 | `ZonX-1.2-windows-x64.zip` |
| Updating from 1.1.1 | `ZonX-1.2-windows-x64-update.zip` |

For a new installation, extract the full ZIP to a writable folder and open `Launch ZonX.exe`. Select the folder containing your own game files. See [Setup](setup-and-quickstart.md) for hardware and input options.

To update, close ZonX and back up your installation. Copy the contents of the update’s `ZonX` folder into your current folder beside `configure.cmd`. Replace matching files and keep a copy of custom script edits. Keep your cache, saves and settings.

Point shortcuts to `Launch ZonX.exe`. If you use a per-game GPU profile, check that it includes `bin\ZonX.exe`. The update leaves the previous executables in place. You can remove those after confirming the new launcher works.

## Verifying a download

Compare the SHA-256 values on the release page with the output of `Get-FileHash -Algorithm SHA256` for your download. The launcher and runtime hashes also appear in `BUILD.txt`. A match verifies the file identity. Leave antivirus protection enabled and report any detections with the exact hash and detection name.
