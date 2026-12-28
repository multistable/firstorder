The Terraform modules.

Each folder below this one that holds a file `<name>.tf` is a module, written in the language that Terraform and OpenTofu both read. No check of this member reaches a cloud or a registry: each holds a module with the pinned Terraform and tflint, given no credential and nothing of a person's own settings.

## Rules

- **Each file is laid out as `terraform fmt` lays it out,** so that a change shows what changed. Held by the check `layout`.
- **Each Terraform provider is required with a lower bound, and pinned by the module's lock with its hashes,** so that a module takes what its lock names, and its callers choose their own version above the bound. None but Terraform's own can be required yet, since nothing fills the folder that the checks install from: the change that brings the first module which needs another fills it. Held by TF-001, and by `terraform init -lockfile=readonly`.
- **A module calls no module outside its own folder,** so that no module reaches into another. Held by TF-002.
- **A module reads no state that is kept elsewhere,** so that a plan asks for nothing outside the module. Held by TF-006.
- **Every module holds a test, and every `run` of it plans,** so that a module is seen to plan what it is for and the door makes nothing. Held by TF-003 and TF-004; `terraform test` runs them, in the check `test`.
- **No file of a module's code or of its tests is in JSON,** so that the rules of ours read each call and each `run` that Terraform reads. Held by TF-005.
- **Each module validates, and passes tflint with every rule of its bundled ruleset,** so that what Terraform and its linter refuse is found before a plan. Held by the checks `validate` and `lint`, with [`../tools/xtask/tflint.hcl`](../tools/xtask/tflint.hcl).
- **The checks run Terraform alone, and OpenTofu is not checked:** [`the record`](../docs/decisions/2026-12-25-the-modules-are-checked-with-terraform-alone.md) says why. Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->

- `<module>/.terraform.lock.hcl`: the lock, each Terraform provider at one version, with its hashes.
- `<module>/tests/`: its files of tests, `<name>.tftest.hcl`.

## Language

Owns:

- **module**: a folder below `terraform/` that holds a file `<name>.tf`, as Terraform reads one; a module that it calls is in a folder of its own within it.
- **lock (of a module)**: its `.terraform.lock.hcl`, which names each Terraform provider that it requires at one version, with its hashes. Not the Python tools' lock, `python/uv.lock`.
- **Terraform provider**: a plugin by which Terraform reaches a system, as `hashicorp/aws`, always said with its qualifier.

Never says: provider, alone, for a Terraform provider; workspace; lane; ledger.

## Commands

Put `target/tools/bin` first on your `PATH`, so that `terraform` and `tflint` are the pinned ones.

```sh
cargo xtask verify --member terraform  # every check of the modules
terraform fmt -recursive terraform  # lays the files out
terraform providers lock -platform=linux_amd64 -platform=darwin_arm64  # in a module's folder, writes its lock
```
