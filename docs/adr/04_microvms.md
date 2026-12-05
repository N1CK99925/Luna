# ADR 04: Which microVMs we use

## Context

Every space runs in its own isolated machine, and we want those machines to be
fast to boot and cheap to run. Firecracker is the obvious pick, but it needs
KVM (`/dev/kvm`). Plenty of hosts don't expose it. Most cloud VMs, for
example, don't support nested virtualization, and that includes the Oracle
free tier. On those hosts you can't run Firecracker VMs at all.

So we need a plan for both kinds of host.

## Decision

- **Host has `/dev/kvm` (bare metal, or a VM with nested virtualization):**
  we use [Firecracker](https://firecracker-microvm.github.io/).
- **Host has no `/dev/kvm`:** we'll most likely use
  [Sysbox](https://github.com/nestybox/sysbox). It runs system containers that
  behave a lot like VMs (systemd, Docker inside, and so on) without needing
  hardware virtualization, and it's close to Firecracker on speed and cost.

Luna checks for `/dev/kvm` on the host and picks the backend from that.

## Consequences

- We can run on cheap hosts with no KVM support instead of needing bare metal.
- We have two backends to build and maintain, and they need to look the same
  from the rest of Luna.
- Sysbox gives weaker isolation than a real VM, since containers share the host
  kernel. That's fine for personal and trusted use, but it's something to
  revisit before running untrusted code on shared hosts.
- Sysbox isn't final yet. If we find something better for no-KVM hosts, this
  ADR gets updated.
