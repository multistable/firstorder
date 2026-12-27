# SPDX-License-Identifier: Apache-2.0
# What tflint holds each module of `terraform/` to, and the only settings that the check
# `lint` gives it: a module's own `.tflint.hcl` is not read. The rules are those of the
# ruleset that tflint bundles, every one of them, so that no plugin is fetched.

config {
  call_module_type = "local"
}

plugin "terraform" {
  enabled = true
  preset  = "all"
}
