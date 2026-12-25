# ntboot-sleep

A Native Windows NT application that delays the boot process.

## Building

```sh
git clone https://github.com/RavuAlHemio/ntboot-sleep.git
cd ntboot-sleep
git submodule update --init
ninja
```

A `x86_64-w64-mingw32-gcc` toolchain and a Rust toolchain with the `x86_64-pc-windows-gnu` target
are required.

Due to the necessity of using questionable linker flags, no "real" build system is provided; both
CMake and Meson were confused by the whole situation.

## Installing

1. Copy `ntboot-sleep.exe` on your Windows system to `%windir%\System32`.
2. In the registry key `HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Session Manager`, edit
   the value `BootExecute`, appending `ntboot-sleep` to the end.

By default, `BootExecute` probably has this value:

```
autocheck autochk *
```

Modify it to read the following:

```
autocheck autochk *
ntboot-sleep
```

## Debugging

You will have to attach a kernel debugger to the target system.

`ntboot-sleep` outputs debug messages on the `AUTOCHK` channel, which isn't turned on by default. To
enable it, you have the following options:

1. Change the debug level on a running system through the debugger. The relevant symbol is
   `Kd_AUTOCHK_Mask` in the `nt` module; in WinDbg, the command is
   `ed nt!Kd_AUTOCHK_Mask 0xffffffff`.

2. Configure Windows to always set this mask value on boot. Open or create the registry key
   `HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Session Manager\Debug Print Filter`, then
   add a DWORD value named `AUTOCHK` and set its hex value to `ffffffff`. Note that in contrast to
   setting the option via the debugger, this change only takes effect on the next reboot.

Your debugger should then display the messages passed to it by `ntboot-sleep` through the kernel.
