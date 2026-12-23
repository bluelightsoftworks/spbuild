# Execution flow

Current build flow; the planned [dependency tree](dependency_tree.md) is not used yet.

```mermaid
flowchart TD
    config["Load config and select target"] --> checks{"Valid config and target?<br/>Linux host, no cycles, target supported"}
    checks -->|No| error([Exit with error])
    checks -->|Yes| prepare["Prepare build directories"]
    prepare --> more{"More projects?"}
    more -->|No| done([Build complete])
    more -->|Yes| built{Already built?}
    built -->|Yes| more
    built -->|No| deps["Resolve dependencies<br/>local projects and external packages"]
    deps --> local["Build unbuilt local dependencies first"]
    local --> compile["Compile source files"]
    compile --> static{Static library?}
    static -->|Yes| mark_built["Mark project built"]
    static -->|No| link["Link project"]
    link --> windows{Windows executable?}
    windows -->|Yes| dlls["Resolve/copy DLLs"]
    windows -->|No| mark_built
    dlls --> mark_built
    mark_built --> more
```

Errors stop the build.
