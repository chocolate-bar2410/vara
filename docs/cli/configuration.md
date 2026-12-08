---
title: configuration
---

Vara projects are managed using the `vara.toml` file.


## project
Fields which control basic settings for the project.

### `project.bin`

```toml
[project]
bin = "./src/main.luau"
```

The entry point of the vara application.
If no files were given when calling `vara run` it will default to this file.

### `project.test`

```toml
[project]
test = "./tests"
```

The directory which contains files used for testing (`.spec.luau` files).  
If no files or directories were given when calling `vara test` it will default to this file/directory.

## permissions
Controls whether certain features can be used

### `permissions.net`

```toml
[permissions]
net = true
```

Determines if a program can access networking functionality found in `@vara/net`.

### `permissions.ffi`

```toml
[permissions]
ffi = true
```

Determines if a program can interract with foreign libraries using `@vara/ffi`.