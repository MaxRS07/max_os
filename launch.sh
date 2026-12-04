ARGS=()
IMG="/Users/max/Desktop/maxos.img"
# Loop through all arguments
while [[ $# -gt 0 ]]; do
  case "$1" in
    # enables the debug logger
    -d|--debug)
      ARGS+=("debug=1")
      shift
      ;;
    # Forces the disk to remount all drives, overwriting current metadata.
    -mt|--remount)
      ARGS+=("remount=1")
      shift
      ;;
    -img)
      if [[ -z "${2:-}" ]]; then
        echo "Error: $1 requires a file path" >&2
        exit 1
      fi
      IMG="$2"
      shift 2
      ;;
    *)
    # TODO add help page
      shift
      ;;
  esac
done

JOIN_ARGS=$(IFS=,; echo "${ARGS[*]}")

if (RUSTFLAGS="-A warnings" cargo build --release) then
  cargo objcopy --release -p max_os --bin maxos -- -O binary os.bin || { echo "objcopy failed"; exit 1; }
  qemu-system-riscv64 \
    -m 1G \
    -machine virt \
    -bios none \
    -kernel os.bin \
    -monitor none \
    -global virtio-mmio.force-legacy=false \
    -device virtio-gpu-device,xres=1280,yres=960 \
    -device virtio-keyboard-device \
    -device virtio-tablet-device \
    -drive file=${IMG},format=raw,id=usb_backend,if=none \
    -device virtio-blk-device,drive=usb_backend \
    -device virtio-net-device,netdev=net0 \
    -netdev user,id=net0,hostfwd=tcp::10022-:22 \
    -display cocoa,zoom-to-fit=on \
    -serial stdio \
    -append "${JOIN_ARGS}"
else
  echo "Build failed"
  exit 1
fi

