# Grounding: prior art on the questions ventus faces

This directory holds what other projects do on questions ventus faces, as a prior-art survey
established it. It holds one file per investigated project. A later survey of the same project
rewrites its file in place.

Each file names its sources and the date they were read. Each file keeps what the sources state
apart from the survey's own implications for ventus, which are labelled as the survey's. A
conclusion the survey drew and no source states is marked "(inference)". A measurement of a
project's behaviour, with the command that takes it again, is kept in that project's file, its one
home, which a decision resting on it cites.

The files use ventus's current term "backend", for a program ventus talks to, where the survey
wrote "adaptation". Where an implication speaks of "the proposal", it means the protocol ventus
proposed when the survey was taken. A bracketed note after "section N" says which section of the
survey the number named.

## Files

- [LSP](lsp.md): the Language Server Protocol, between an editor and a language server.
- [DAP](dap.md): the Debug Adapter Protocol, between an editor and a debugger.
- [BSP](bsp.md): the Build Server Protocol, between an editor and a build tool.
- [MCP](mcp.md): the Model Context Protocol, JSON-RPC framed one message per line over stdio.
- [go-plugin](go-plugin.md): HashiCorp's plugin system for Go, over RPC with a stdout handshake.
- [Jupyter messaging](jupyter-messaging.md): the protocol between Jupyter clients and kernels.
- [JSON-RPC 2.0](json-rpc.md): the transport-agnostic remote procedure call format.
- [PSI/J](psij.md): a portable job submission API for HPC schedulers.
- [DRMAA 2](drmaa2.md): the Open Grid Forum's job submission API for resource managers.
- [Snakemake executor plugins](snakemake-executor-plugins.md): the interface of Snakemake's
  job executors.
- [Nextflow](nextflow.md): the executors of the Nextflow workflow system.
- [Parsl](parsl.md): a Python parallel scripting library, its providers and job states.
- [Flux jobspec](flux-jobspec.md): the job description format of the Flux resource manager.
- [CTest](ctest.md): CMake's test driver, its resource allocation and its fixtures.
