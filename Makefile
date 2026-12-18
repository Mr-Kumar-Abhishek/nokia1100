ELF := target/release/n1100-os
BIN := target/release/n1100-os.bin
MAX_FLASH := 2097152

.PHONY: all elf bin size test clean

all: size

elf:
	cargo build --release -p n1100-os

bin: elf
	objcopy -O binary $(ELF) $(BIN)

size: bin
	@SZ=$$(wc -c < $(BIN)); \
	echo "Firmware image: $(BIN) ($$SZ / $(MAX_FLASH) bytes)"; \
	if [ "$$SZ" -gt "$(MAX_FLASH)" ]; then \
		echo "ERROR: Firmware exceeds 2 MB Nokia 1100 internal flash!"; \
		exit 1; \
	fi

test:
	cargo test --lib --workspace

clean:
	cargo clean
