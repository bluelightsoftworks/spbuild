# The spbuild Configuration File

The configuration file or "config file" is the single way to configure an sp project. It is written in a yaml format and
is usually named sp.yaml, although you can name it however you want, as shown
in the [example solution](https://github.com/bluelightsoftworks/spbuild/tree/main/example_solution).

Here is an example of a simple configuration file:

```yaml
name: ExampleSolution
version: 1.0.0
projects:
  - name: ExampleProject
    version: 1.0.0
    project_type: Executable
    cpp_version: 17
    target_platforms:
      - win
      - linux
    target_archs:
      - x86_64
      - x86
    path: ./alpha/
    entrypoint: main.cpp
    dependencies:
      - name: ProjectBeta   # local dependency
        version: ^2.0.0

    additional_includes: [ ]
    additional_static_libs: [ ]
```

## Top level keys

These define the overall solution configuration.

| Key      | Type            | Description                         |
|----------|-----------------|-------------------------------------|
| name     | string          | The name of the solution            |
| version  | string (SemVer) | The version of the solution         |
| projects | list            | The list of the solution's projects |

## Project keys

Each project is defined by a dictionary with its own keys.

| Key                    | Type               | Description                                         | Possible Values                            |
|------------------------|--------------------|-----------------------------------------------------|--------------------------------------------|
| name                   | string             | The name of the project                             | -                                          |
| version                | string (SemVer)    | The version of the project                          | -                                          |
| project_type           | enum               | Values                                              | `Executable`, `StaticLib`, `DynamicLib`    |
| cpp_version            | integer            | The C++ standard version                            | `11`, `14`, `17`, `20`                     |
| target_platforms       | list of enums      | The target platforms for the project                | `win`, `linux`, `macos`                    |                 
| target_archs           | list of enums      | The target architectures for the project            | `x86`, `x86_64`, `arm`, `arm64`, `riscv64` |
| path                   | string (path)      | The path to the proejct relative to the config file | -                                          |
| entrypoint             | string (path)      | Required for executale, unused for libraries        | -                                          |
| dependencies           | `Dependency[]`     | The list of dependencies for the project            | either local or external packages          |
| additional_includes    | `string[]` (paths) | Additional include directories for the project      | -                                          |
| additional_static_libs | `string[]` (paths) | Additional static libraries for the project         | -                                          |
