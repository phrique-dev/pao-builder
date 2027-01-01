# Pão
A fast C/C++ builder (*in pre-alpha version*)

## Install
Clone this repository and make sure to have cargo install on your machine.
Follow this commands bellow:

```bash
cargo build -r
cargo install --path .
```

## How to use
### Create a new project:
```bash
pao new # create a project in current workspace
```

| `new` args                        | output                                     |
|-----------------------------------|--------------------------------------------|
| `-c foo` or `--create-folder foo` | creates a folder to the project `foo`      |
| `--lib`                           | sets if the project is a lib (not working) |
| `--c`                             | sets the default project language to C     |

### Versions
```bash
pao new foo stdcpp=20 stdc=99 # set the default C/C++ version
```

### Build
Compile the code with: 
```bash
pao build
```

| `build` args        | output                    |
|---------------------|---------------------------|
| `-r` or `--release` | set a release compilation |
| `-q` or `--quiet`   | set quiet mode            |

### Run
Run the program:
```bash
pao run
```

| `run` args          | output                    |
|---------------------|---------------------------|
| `-r` or `--release` | runs on release mode      |
| `-q` or `--quiet`   | runs on quient mode       |

## Pão project structure
Pão use this project structure to work, do not change this.
```
project/
  build/
    release/
      hello.obj
      hello.exe
    debug/
      hello.obj
      hello.exe
  src/
    main.cpp
  pao-config.json
```

## Config file
Pão uses `json` files for make configurations. Like this:
```json
{
  "package": "foo",
  "version": "1.0.0",
  "lib": false,
  "default_language": "C++",
  "std_cpp": 20,
  "std_c": 17,
  "prefer_compiler": "GCC",
  // still in development
  "dependencies": []
}
```

## Compilers Supported
| compiler | is supported |
|----------|--------------|
| `MSVC`   | supported    |
| `GCC`    | not yet      |
| `CLANG`  | not yet      |
