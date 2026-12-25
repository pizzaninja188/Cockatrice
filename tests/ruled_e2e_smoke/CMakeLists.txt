# Ruled E2E smoke test (refactor roadmap Step 3): real servatrice + real tricerules-server +
# two scripted protobuf-level clients over TCP. Only built when the server target exists.
# The test SKIPs at runtime if either binary is missing (RULED_E2E_REQUIRE=1 makes that a failure).

add_executable(ruled_e2e_smoke_test ${VERSION_STRING_CPP}
  ruled_e2e_smoke_test.cpp
  ruled_e2e_client.cpp
  ruled_e2e_session.cpp
  ruled_e2e_observed_state.cpp
  ruled_e2e_opening_driver.cpp
  ruled_e2e_seeded_driver.cpp
  ruled_e2e_format_test.cpp
  ruled_e2e_harness_test.cpp
  ruled_e2e_seeded_game_test.cpp
  ruled_e2e_opening_diagnostics_test.cpp
  ruled_e2e_stack_windows_test.cpp
  ruled_e2e_automation_test.cpp
  ruled_e2e_casting_payments_test.cpp
  ruled_e2e_tamiyo_test.cpp
  ruled_e2e_jetsam_test.cpp
  ruled_e2e_kaya_test.cpp
  ruled_e2e_ajani_test.cpp
  ruled_e2e_vronos_test.cpp
  ruled_e2e_as_foretold_test.cpp
  ruled_e2e_gemstone_test.cpp
  ruled_e2e_arena_test.cpp
  ruled_e2e_token_copies_test.cpp
  ruled_e2e_discard_alternatives_test.cpp
  ruled_e2e_preparation_test.cpp
  ruled_e2e_storm_test.cpp
  ruled_e2e_zones_visibility_test.cpp
  ruled_e2e_combat_permanents_test.cpp
  ruled_e2e_multiplayer_test.cpp
  ruled_e2e_proliferate_test.cpp
)

if(NOT GTEST_FOUND)
  add_dependencies(ruled_e2e_smoke_test gtest)
endif()

# The test spawns the servatrice and tricerules-server binaries; inject their paths.
if(NOT TRICERULES_BIN)
  # WITH_RULES_ENGINE not enabled in this tree; fall back to the standard cargo output path
  # (a manual `cargo build --release` also lands there).
  if(WIN32)
    set(TRICERULES_BIN "${CMAKE_SOURCE_DIR}/tricerules/target/release/tricerules-server.exe")
  else()
    set(TRICERULES_BIN "${CMAKE_SOURCE_DIR}/tricerules/target/release/tricerules-server")
  endif()
endif()
get_filename_component(TRICERULES_RELEASE_DIR "${TRICERULES_BIN}" DIRECTORY)
target_compile_definitions(
  ruled_e2e_smoke_test PRIVATE RULED_E2E_SERVATRICE_PATH="$<TARGET_FILE:servatrice>"
                               RULED_E2E_TRICERULES_PATH="${TRICERULES_BIN}"
                               RULED_E2E_REPLAY_PATH="${TRICERULES_RELEASE_DIR}/tricerules-replay${CMAKE_EXECUTABLE_SUFFIX}"
                               RULED_E2E_CAPTURE_TOOL_PATH="$<TARGET_FILE:ruled-capture-tool>"
                               RULED_E2E_CLIENT_PATH="$<TARGET_FILE:cockatrice>"
                               RULED_E2E_QT_PLATFORMS="${QT_PLUGINS_DIR}/platforms"
                               RULED_E2E_REPO="${CMAKE_SOURCE_DIR}"
)

# Make sure the binaries the test spawns are up to date when the test builds.
add_dependencies(ruled_e2e_smoke_test servatrice)
add_dependencies(ruled_e2e_smoke_test ruled-capture-tool cockatrice)
if(TARGET tricerules)
  add_dependencies(ruled_e2e_smoke_test tricerules)
endif()

target_link_libraries(
  ruled_e2e_smoke_test
  PRIVATE libcockatrice_protocol
  PRIVATE Threads::Threads
  PRIVATE ${GTEST_BOTH_LIBRARIES}
  PRIVATE ${TEST_QT_MODULES}
)

add_test(NAME ruled_e2e_smoke_test COMMAND ruled_e2e_smoke_test)
# This runs the entire serial network suite; individual waits remain bounded in the harness.
set_tests_properties(ruled_e2e_smoke_test PROPERTIES TIMEOUT 600)
