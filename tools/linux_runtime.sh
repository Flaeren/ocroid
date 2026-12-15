# To be sourced, on Linux: gets Microsoft's own build of ONNX Runtime and makes cargo link to it.
# The ready-made one the `ort` crate downloads wants glibc 2.38 (Ubuntu 24.04); Microsoft's starts on older systems too.
# It is a shared library, so it travels in the package (tools/package.sh).
ort_version=1.31.0
ort_sha256=cc5c72baf5ae5c8238a6841f0897227be2d02826b9cf98eaf02fdefaeeb03a57
ort_name="onnxruntime-linux-x64-$ort_version"
ort_dir="$PWD/target/$ort_name"
if [ ! -f "$ort_dir/lib/libonnxruntime.so.1" ]; then
  mkdir -p target
  curl -fsSL -o "target/$ort_name.tgz" "https://github.com/microsoft/onnxruntime/releases/download/v$ort_version/$ort_name.tgz"
  echo "$ort_sha256  target/$ort_name.tgz" | sha256sum -c - || { rm -f "target/$ort_name.tgz"; exit 1; }
  tar xzf "target/$ort_name.tgz" -C target
fi
export ORT_LIB_LOCATION="$ort_dir/lib" ORT_PREFER_DYNAMIC_LINK=1
export LD_LIBRARY_PATH="$ort_dir/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
