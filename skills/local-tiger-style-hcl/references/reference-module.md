# Reference Module

The reference is a complete, provider-free module: it computes the
per-tenant subnet plan for a small fleet — the arithmetic and
validation core every network module grows around — from bounded,
validated inputs. Because it declares no providers, `fmt` and
`validate` are its full gates (main guide, Filesystem/Processes), and its
outputs can be unit-tested by any consumer. Its bounds follow the main
guide's Bound Everything section; every variable is typed, described, and
validated (Assertions); the single `for_each`-shaped local is keyed by
stable tenant names (Control Flow).

```hcl
terraform {
  required_version = ">= 1.10"

  required_providers {}
}

variable "base_cidr" {
  type        = string
  description = "Tenant network supernet, as a CIDR with prefix length 16 to 24."

  validation {
    condition     = can(cidrhost(var.base_cidr, 0)) && tonumber(split("/", var.base_cidr)[1]) >= 16 && tonumber(split("/", var.base_cidr)[1]) <= 24
    error_message = "base_cidr must be a valid CIDR with a prefix length between /16 and /24."
  }
}

variable "tenants" {
  type        = map(number)
  description = "Tenant name to requested subnet count, per tenant. At most 32 tenants, at most 16 subnets each."

  validation {
    condition     = length(var.tenants) <= 32
    error_message = "tenants must contain at most 32 tenants."
  }

  validation {
    condition     = alltrue([for count in values(var.tenants) : count >= 1 && count <= 16])
    error_message = "each tenant must request between 1 and 16 subnets."
  }

  # Cross-variable rule (main guide, Assertions): the requested subnets
  # must fit the address space base_cidr leaves under the subnet
  # prefix. Stated here so the failure is this message, not a
  # cidrsubnet error from deep in the locals.
  validation {
    condition     = sum(values(var.tenants)) <= pow(2, var.subnet_prefix_length - tonumber(split("/", var.base_cidr)[1]))
    error_message = "requested subnets exceed the base_cidr address space: reduce tenant counts or widen base_cidr."
  }
}

variable "subnet_prefix_length" {
  type        = number
  description = "Prefix length of each carved subnet. Must exceed the base_cidr prefix length by at most 8 bits."
  default     = 24

  validation {
    condition     = var.subnet_prefix_length >= 17 && var.subnet_prefix_length <= 32
    error_message = "subnet_prefix_length must be between 17 and 32."
  }
}

locals {
  # New bits added to the base prefix to reach each subnet's prefix.
  new_bits = var.subnet_prefix_length - tonumber(split("/", var.base_cidr)[1])

  # Flattened tenant/subnet pairs, keyed by a stable "tenant/index"
  # string so removals address exactly one subnet (Control Flow).
  tenant_subnets = merge([
    for tenant, count in var.tenants : {
      for index in range(count) :
      "${tenant}/${index}" => {
        tenant = tenant
        index  = index
      }
    }
  ]...)

  # Deterministic global ordering of the pairs, so CIDRs are assigned
  # in key order, never on iteration accidents (Determinism).
  ordered_keys = sort(keys(local.tenant_subnets))

  subnets = {
    for position, key in local.ordered_keys :
    key => cidrsubnet(var.base_cidr, local.new_bits, position)
  }
}

output "subnets_by_tenant" {
  description = "Map of tenant name to its allocated subnet CIDRs, in allocation order."
  value = {
    for tenant in keys(var.tenants) :
    tenant => [
      for key in local.ordered_keys :
      local.subnets[key]
      if local.tenant_subnets[key].tenant == tenant
    ]
  }
}

output "subnet_count_total" {
  description = "Total number of allocated subnets across all tenants."
  value       = length(local.subnets)
}
```

A caller exercising it (the validation test case):

```hcl
module "tenant_network" {
  source = "./modules/tenant-network"

  base_cidr = "10.42.0.0/16"
  tenants = {
    alpha = 2
    beta  = 1
  }
  subnet_prefix_length = 24
}
# subnets_by_tenant == { alpha = ["10.42.0.0/24", "10.42.1.0/24"],
#                        beta  = ["10.42.2.0/24"] }
```

---

## Suggested Repository Layout

```text
infrastructure/
  modules/
    tenant-network/
      terraform.tf          # settings and version pins
      variables.tf
      locals.tf
      main.tf
      outputs.tf
      README.md             # generated docs + hand-written purpose
  roots/
    prod-network/
      terraform.tf
      main.tf               # module calls composing the children
      terraform.tfvars.example
  .terraform.lock.hcl       # per root, committed
```
