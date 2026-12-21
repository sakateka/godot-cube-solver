CARGO_TARGET_DIR ?= $(CURDIR)/rust/target
export CARGO_TARGET_DIR
CARGO_FLAGS := --manifest-path rust/Cargo.toml --release --locked
BIN := addons/solver/bin
NDK_HOST ?= linux-x86_64
NDK_BIN := $(ANDROID_NDK_HOME)/toolchains/llvm/prebuilt/$(NDK_HOST)/bin

.PHONY: linux android macos ios windows test
linux:
	cargo build $(CARGO_FLAGS)
	mkdir -p $(BIN)/linux
	cp "$(CARGO_TARGET_DIR)/release/libcube_solver.so" $(BIN)/linux/

android:
	CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$(NDK_BIN)/aarch64-linux-android21-clang" \
	CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384" \
	cargo build $(CARGO_FLAGS) --target aarch64-linux-android
	mkdir -p $(BIN)/android
	cp "$(CARGO_TARGET_DIR)/aarch64-linux-android/release/libcube_solver.so" $(BIN)/android/

macos:
	cargo build $(CARGO_FLAGS)
	mkdir -p $(BIN)/macos
	cp "$(CARGO_TARGET_DIR)/release/libcube_solver.dylib" $(BIN)/macos/

ios:
	cargo rustc $(CARGO_FLAGS) --target aarch64-apple-ios --crate-type staticlib
	mkdir -p $(BIN)/ios
	cp "$(CARGO_TARGET_DIR)/aarch64-apple-ios/release/libcube_solver.a" $(BIN)/ios/

windows:
	cargo build $(CARGO_FLAGS)
	mkdir -p $(BIN)/windows
	cp "$(CARGO_TARGET_DIR)/release/cube_solver.dll" $(BIN)/windows/

GODOT ?= godot
test: linux
	cargo test $(CARGO_FLAGS)
	"$(GODOT)" --headless --editor --import
	"$(GODOT)" --headless --script tests/solver.gd
	"$(GODOT)" --headless --script tests/cube_sizes.gd
	"$(GODOT)" --headless --script tests/ui_flow.gd
