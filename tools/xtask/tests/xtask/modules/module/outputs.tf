# SPDX-License-Identifier: Apache-2.0

output "said" {
  description = "What the module said."
  value       = terraform_data.said.output
}
