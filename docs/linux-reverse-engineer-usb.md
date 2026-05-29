# Reverse Engineering USB-PORTS

## Setup

Get device info

```bash
lsusb
#Bus 001 Device 002: ID 19f7:0078 RODE Microphones RODECaster Pro II

lsusb -v -d 19f7:0078
```

```bash
#Load the usbmon kernel module
sudo modprobe usbmon

# Find which bus your device is on (from lsusb output, e.g. Bus 002)
ls /dev/usbmon*
```
