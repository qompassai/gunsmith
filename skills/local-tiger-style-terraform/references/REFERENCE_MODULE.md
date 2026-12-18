# Tiger Style Terraform — Reference Module

Detail file for `TIGER_STYLE_TERRAFORM.md` §31. Open when building or validating a module against the worked example.

## 31. Reference Module

A complete module that obeys this guide: a **service registry** that
records a bounded set of services and the values it guarantees about
them. It uses only the built-in provider (`terraform_data`), so the
whole gate — `init`, `validate`, `terraform test` — runs offline.
Extraction contract for validation: each `####` heading names the file
the following code block is written to, under a scratch directory.

#### versions.tf

```hcl
terraform {
  required_version = ">= 1.7.0"

  # This module uses only the built-in provider
  # (terraform.io/builtin/terraform), which ships inside Terraform
  # itself and takes no version constraint, so there is deliberately
  # no required_providers block: there is nothing external to pin.
  # A module that uses external providers declares every one of them
  # here with source and a bounded version constraint (guide §25).
}
```

#### variables.tf

```hcl
variable "environment" {
  type        = string
  description = "Deployment environment the registry describes: dev, staging, or prod."

  validation {
    condition     = contains(["dev", "prod", "staging"], var.environment)
    error_message = "environment must be one of dev, prod, staging."
  }
}

variable "services" {
  type = map(object({
    public         = bool
    replicas       = number
    retention_days = number
  }))
  description = "Services to register, keyed by stable service name: at most 64 services, each running 1-16 replicas with 7-365 retention_days."
  default     = {}

  validation {
    condition     = length(var.services) <= 64
    error_message = "services may name at most 64 entries; split the registry instead of growing one apply without bound."
  }

  validation {
    condition = alltrue([
      for name, svc in var.services :
      can(regex("^[a-z][a-z0-9-]{1,30}$", name))
    ])
    error_message = "service names must be 2-31 characters of lowercase letters, digits, and hyphens, starting with a letter."
  }

  validation {
    condition = alltrue([
      for svc in values(var.services) :
      svc.replicas >= 1 && svc.replicas <= 16 && svc.retention_days >= 7 && svc.retention_days <= 365
    ])
    error_message = "each service must run 1-16 replicas with retention_days between 7 and 365."
  }
}
```

#### main.tf

```hcl
locals {
  # Keys are sorted once so every output derived from the registry is
  # deterministic regardless of the caller's map construction order.
  service_names = sort(keys(var.services))

  tags = {
    environment = var.environment
    managed_by  = "terraform"
  }
}

resource "terraform_data" "service" {
  for_each = var.services

  input = {
    environment    = var.environment
    name           = each.key
    public         = each.value.public
    replicas       = each.value.replicas
    retention_days = each.value.retention_days
    tags           = local.tags
  }

  lifecycle {
    # Production registries keep at least a month of history. The
    # variable contract (7-365 days) cannot see the environment, so
    # this cross-field rule lives in a precondition (guide §4).
    precondition {
      condition     = var.environment != "prod" || each.value.retention_days >= 30
      error_message = "prod services must retain at least 30 days; shorten retention in a non-prod registry first."
    }
  }
}
```

#### outputs.tf

```hcl
output "catalog" {
  description = "The registered services keyed by name, with the values the registry guarantees."
  value = {
    for name in local.service_names : name => {
      public         = var.services[name].public
      replicas       = var.services[name].replicas
      retention_days = var.services[name].retention_days
    }
  }
}

output "service_count" {
  description = "Number of registered services."
  value       = length(local.service_names)
}
```

#### tests/registry.tftest.hcl

```hcl
variables {
  environment = "dev"
  services = {
    api = {
      public         = true
      replicas       = 2
      retention_days = 30
    }
  }
}

run "accepts_boundary_values" {
  command = plan

  variables {
    services = {
      edge = {
        public         = false
        replicas       = 16
        retention_days = 365
      }
    }
  }

  assert {
    condition     = output.service_count == 1
    error_message = "the registry must report exactly the services it was given."
  }
}

run "rejects_excess_replicas" {
  command = plan

  variables {
    services = {
      api = {
        public         = true
        replicas       = 17
        retention_days = 30
      }
    }
  }

  expect_failures = [
    var.services,
  ]
}

run "rejects_short_prod_retention" {
  command = plan

  variables {
    environment = "prod"
    services = {
      api = {
        public         = true
        replicas       = 2
        retention_days = 7
      }
    }
  }

  expect_failures = [
    terraform_data.service,
  ]
}
```

What the module demonstrates, mapped to the guide: version contract
with the built-in-provider exception stated (§2, §25); every variable
typed, described, and validated, with the collection-length bound
enforced (§4, §5); `for_each` over stable caller-chosen keys (§6, §10);
a cross-field invariant in a lifecycle precondition (§4); sorted keys
for deterministic outputs (§17); and a test file whose runs are half
validation (boundary accepted) and half adversarial (one step past two
different boundaries, each with its expected failure named) (§28).

