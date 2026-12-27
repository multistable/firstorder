# SPDX-License-Identifier: Apache-2.0
# A module of the tests' own, which every check takes: it says a greeting, by Terraform's own
# provider alone, so that no check needs another.

terraform {
  required_version = ">= 1.6"
}

resource "terraform_data" "said" {
  input = var.greeting
}
