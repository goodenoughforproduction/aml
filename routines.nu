#!/usr/bin/env nu

# Project routines. Run with: nu routines.nu <command>

# Show available commands
def main [] {
    print "Commands:\n  execute_unit_tests  Run the cargo test suite"
}

# Run the cargo test suite
def "main execute_unit_tests" [] {
    cargo test --all-targets
    if $env.LAST_EXIT_CODE != 0 {
        error make { msg: "unit tests failed" }
    }
}
