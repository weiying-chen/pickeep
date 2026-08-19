# pickeep

ESP-IDF `std` Rust firmware for a Seeed Studio XIAO ESP32-C3 with an SSD1306 OLED.

## Hardware Defaults

- Chip: ESP32-C3
- Rust target: `riscv32imc-esp-espidf`
- OLED: 0.91 inch SSD1306 I2C, 128x32, address `0x3c`
- OLED SDA: GPIO5
- OLED SCL: GPIO6

## Build

```sh
cd /home/wei-ying-chen/rust/pickeep
. /home/wei-ying-chen/.cargo/env
. /home/wei-ying-chen/export-esp.sh
MCU=esp32c3 cargo build --target riscv32imc-esp-espidf
```

## Flash And Monitor

```sh
cd /home/wei-ying-chen/rust/pickeep
. /home/wei-ying-chen/.cargo/env
. /home/wei-ying-chen/export-esp.sh
MCU=esp32c3 cargo espflash flash --target riscv32imc-esp-espidf --monitor
```
