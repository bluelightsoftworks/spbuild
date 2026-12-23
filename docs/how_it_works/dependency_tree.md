# The Dependency Tree

> **Note:**
> This feature is currently in development and should be available starting from version 0.4.0

## Principle

It is necessary for test suites and build optimization to identify which source files implements which headers to
prevent double or useless compilation or, in the case of test suites depending on Executable projects, double definition
of `main`.

To solve this issue, sp uses a *dependency tree*, in the form of a directed graph, which we will call the DT.
Starting from the project's entry point, sp will go through headers using `gcc -MM`. To prevent this timely process to
be repeated, the built DT is stored in `.sp/dt` and is to be verified, and modified if necessary, whenever a header or
source file is modified.

To account for the fact that a header can be implemented by multiple source files, the tree's nodes will store the
associated file's path, and its references[^1]. The edges will therefore represent a "depends on" relationship between
nodes.

This representation also applies to project-to-project relationships, which will be stored in the same DT with a
different node kind.

On the graph bellow, a full line represents a "references" and a dotted line an "is implemented by".

```mermaid
graph TB
    Alpha[["Project Alpha (Executable)"]]
    Beta[["Project Beta (Library)"]]
    Alpha -->|" depends on "| Beta
    Alpha --> alpha_c(["main.cpp"])
    Beta --> beta_h["beta.hpp"]
    beta_h --> beta_c(["beta.cpp"])
    beta_h --> beta2_c(["beta2.cpp"])

```

[^1]: gcc -MM tells which headers a translation unit includes, not the declarations actually implemented by the source
file. Although planned, symbol-level association is not implemented yet as it is not the project's current priority.
