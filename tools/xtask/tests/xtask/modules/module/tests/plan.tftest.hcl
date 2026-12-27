# SPDX-License-Identifier: Apache-2.0

variables {
  greeting = "hello"
}

run "says_its_greeting" {
  command = plan

  assert {
    condition     = terraform_data.said.input == "hello"
    error_message = "The module does not say its greeting."
  }
}
