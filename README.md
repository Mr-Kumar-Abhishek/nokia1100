# Nokia 1100 Bare-Metal Rust OS (`nokia1100`)

**Project Page:** [https://mr-kumar-abhishek.github.io/nokia1100/](https://mr-kumar-abhishek.github.io/nokia1100/)

A freestanding `#![no_std]` `#![no_main]` operating system kernel and firmware image written in Rust (zero external crates) modeled on the **Nokia 1100** (DCT-4 Series 30, UPP2M ARM7TDMI).

## Target Specifications

| Subsystem | Nokia 1100 Specification | Rust OS Implementation |
|---|---|---|
| **Platform / CPU** | Nokia DCT-4 Series 30 (`UPP2M` ARM7TDMI) | Freestanding `#![no_std]` `#![no_main]` boot & linkers (`aarch64.ld` & `armv4t_upp2m.ld`) |
| **Display** | Monochrome 1-bit graphic LCD, **96 × 65** px (4 lines), dynamic font size, green LED backlight | `n1100-drivers::mono_lcd`: 780-byte packed 1-bit framebuffer, `FontScale::{Normal, Large}` |
| **Flashlight** | Built-in top-edge LED Flashlight (long-press `C` or Menu) | `n1100-drivers::torch`: `TorchDriver` GPIO |
| **Memory & Storage** | **2 MB** ROM/NOR flash, **256 KB** SRAM, **no** card slot; **50** contacts; **10/10/10** call logs; **50** SMS | `n1100-kernel::s30fs`: CRC32 flash store enforcing exact quotas |
| **Network & SIM** | 2G **GSM 900/1800** (850/1900 1100b), Mini-SIM (no GPRS, EDGE, Wi-Fi, BT, IrDA, USB, FM, Camera, Java) | `n1100-drivers::gsm` |
| **Sound** | **Monophonic** piezo buzzer, built-in **Ringtone Composer**, vibration | `n1100-drivers::buzzer` + `n1100-os::apps::composer` |
| **Battery** | Removable **BL-5C Li-Ion 850 mAh** (up to **400 h** standby, **4h 30m** talk) | `n1100-drivers::pmu`: `BatteryBlc5` discharge/charge model |
| **Apps & Games** | T9 predictive text, SMS, Phonebook (50), Call Register (10/10/10), **Snake II**, **Space Impact+**, Composer, Calculator, Stopwatch, Alarm, Reminders, Profiles | `n1100-os` |

## Build & Verify

```bash
make test
make size
readelf -h -l -S target/release/n1100-os
```
