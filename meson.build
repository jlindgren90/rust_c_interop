project(
  'rust_c_interop',
  ['c', 'rust'],
  version: '0.1.0',
  meson_version: '>=1.3.0'
)

# generate C headers for Rust modules
foreach module : ['cfg', 'view']
  custom_target(
    input: 'src/' + module + '.rs',
    output: module + '_rs.h',
    command: [
      'cbindgen',
      '@INPUT@',
      '-l', 'c',
      '-o', '@OUTPUT@'
    ],
    build_by_default: true
  )
endforeach

# generate Rust bindings for C modules
bindings = []
foreach module : ['view_impl']
  bindings += custom_target(
    input: 'src/' + module + '.h',
    output: module + '.rs',
    command: [
      'bindgen',
      '@INPUT@',
      '-o', '@OUTPUT@'
    ],
    build_by_default: true
  )
endforeach

rustlib = static_library(
  'rustlib',
  ['src/lib.rs', bindings],
  rust_abi: 'c',
  install: false
)

executable(
  'main',
  'src/main.c',
  'src/view_impl.c',
  include_directories: '.',
  link_with: rustlib
)
