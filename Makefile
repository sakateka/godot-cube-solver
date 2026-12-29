CARGO_TARGET_DIR ?= $(CURDIR)/rust/target
export CARGO_TARGET_DIR
CARGO_FLAGS := --manifest-path rust/Cargo.toml --release --locked
BIN := addons/solver/bin
NDK_HOST ?= linux-x86_64
NDK_BIN := $(ANDROID_NDK_HOME)/toolchains/llvm/prebuilt/$(NDK_HOST)/bin

# An open Godot process may still have the library mapped into memory.
# Replace the directory entry only once the new file is complete.
define stage_library
	mkdir -p $(BIN)/$@
	cp "$(CARGO_TARGET_DIR)/$(1)" "$(BIN)/$@/$(notdir $(1)).tmp"
	mv "$(BIN)/$@/$(notdir $(1)).tmp" "$(BIN)/$@/$(notdir $(1))"
endef

.PHONY: linux android macos ios windows test
linux:
	cargo build $(CARGO_FLAGS)
	$(call stage_library,release/libcube_solver.so)

android:
	CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$(NDK_BIN)/aarch64-linux-android21-clang" \
	CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384" \
	cargo build $(CARGO_FLAGS) --target aarch64-linux-android
	$(call stage_library,aarch64-linux-android/release/libcube_solver.so)

macos:
	cargo build $(CARGO_FLAGS)
	$(call stage_library,release/libcube_solver.dylib)

ios:
	cargo rustc $(CARGO_FLAGS) --target aarch64-apple-ios --crate-type staticlib
	$(call stage_library,aarch64-apple-ios/release/libcube_solver.a)

windows:
	cargo build $(CARGO_FLAGS)
	$(call stage_library,release/cube_solver.dll)

# Load the extension before the first headless scan to avoid a crash while
# Godot generates its class documentation (godotengine/godot#111048).
linux macos windows: | .godot/extension_list.cfg

.godot/extension_list.cfg:
	mkdir -p $(@D)
	printf '%s\n' 'res://addons/solver/cube_solver.gdextension' > "$@"

GODOT ?= godot
test: linux
	cargo test $(CARGO_FLAGS)
	"$(GODOT)" --headless --editor --import
	"$(GODOT)" --headless --script tests/solver.gd
	"$(GODOT)" --headless --script tests/cube_sizes.gd
	"$(GODOT)" --headless --script tests/ui_flow.gd
	"$(GODOT)" --headless --script tests/scanner.gd
