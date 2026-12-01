# Luna Architecture

Luna is a local-first development runtime that allows developers and AI agents to execute and manage workloads across local and remote compute environments through a unified CLI.

The local machine is the primary interface for interacting with Luna. Users should be able to create, manage, inspect, and interact with workloads without depending on a cloud-hosted development environment.

Luna distinguishes between local operations and remote execution. Commands run locally by default, while `luna exec` explicitly dispatches a workload to a remote execution environment.

The runtime is designed around three architectural concerns:

- **Control:** Local orchestration, workload coordination, configuration, and communication with execution infrastructure.
- **Execution:** Running and managing workloads across available compute resources.
- **Connectivity:** Providing access to remote terminals, forwarded ports, and communication between environments.

These concerns must remain independently evolvable while providing a coherent development experience.

Luna supports both infrastructure managed by Luna and user-provided infrastructure through BYOC. The execution model must not depend on a particular cloud provider or compute implementation.
