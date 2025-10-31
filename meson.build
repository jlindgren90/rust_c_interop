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
      '--lang', 'c',
      '--output', '@OUTPUT@'
    ],
    build_by_default: true
  )
endforeach

rustlib = static_library(
  'rustlib',
  'src/lib.rs',
  rust_abi: 'c',
  install: false
)

executable(
  'main',
  'src/main.c',
  include_directories: '.',
  link_with: rustlib
)
