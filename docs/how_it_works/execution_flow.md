# Execution Process

Here is the abstracted build process

```mermaid
graph TD
    A[`sp build`] --> B[parse config]
    B --> C[Gather external dependencies]
    C --> D[Discover local dependencies]
    D --> E[Build dependency] --> D
    D --> F[Link projects]
```