# resvg draws SVG images (svg/): cargo builds it into a static library. The
# crate versions are pinned by svg/Cargo.lock.
find_program(CARGO cargo HINTS "$ENV{CARGO_HOME}/bin" "$ENV{USERPROFILE}/.cargo/bin")
if(NOT CARGO)
    message(FATAL_ERROR "Tinta's SVG renderer needs Rust: install it from https://rustup.rs")
endif()
if(CMAKE_GENERATOR_PLATFORM STREQUAL "ARM64" OR CMAKE_SYSTEM_PROCESSOR MATCHES "^(ARM64|aarch64)$")
    set(SVG_TARGET aarch64-pc-windows-msvc)
else()
    set(SVG_TARGET x86_64-pc-windows-msvc)
endif()

set(SVG_CRATE "${CMAKE_SOURCE_DIR}/svg")
set(SVG_LIB "${CMAKE_CURRENT_BINARY_DIR}/${SVG_TARGET}/release/tinta_svg.lib")
file(GLOB SVG_RUST CONFIGURE_DEPENDS "${SVG_CRATE}/src/*.rs")
# crt-static: the same static C runtime as the rest of the executable
add_custom_command(OUTPUT "${SVG_LIB}"
    COMMAND "${CMAKE_COMMAND}" -E env "RUSTFLAGS=-C target-feature=+crt-static"
        "${CARGO}" build --release --locked --target ${SVG_TARGET}
        --manifest-path "${SVG_CRATE}/Cargo.toml" --target-dir "${CMAKE_CURRENT_BINARY_DIR}"
    DEPENDS ${SVG_RUST} "${SVG_CRATE}/Cargo.toml" "${SVG_CRATE}/Cargo.lock"
    COMMENT "Building the SVG renderer" VERBATIM)
add_custom_target(tinta_svg_build DEPENDS "${SVG_LIB}")

add_library(tinta_svg INTERFACE)
add_dependencies(tinta_svg tinta_svg_build)
target_link_libraries(tinta_svg INTERFACE "${SVG_LIB}" ntdll userenv ws2_32 dbghelp synchronization)
