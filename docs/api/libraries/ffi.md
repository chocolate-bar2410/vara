---
icon: octicons/triangle-16
---

<h1 class = "API-header" markdown> 
<span class="API-icon" markdown>:octicons-triangle-24:</span> 
ffi
</h1>

Vara's library for interracting with foreign code.

!!! warning
    This feature cannot be used until you enable [permissions.ffi](../../cli/configuration.md#permissionsffi)

=== "luau"
    ```luau
    local ffi = require("@vara/ffi")
    
    local lib = ffi.DlOpen(`demo_scripts/ffi/test.{ffi.Suffix}`)
        :Define("add",{"int","int"},"int")
        :Define("get_message",{},"string")
    
    print(lib.get_message())
    ```
=== "C++"
    ```c++
    #include <iostream>

    extern "C" {
        __declspec(dllexport) int add(int a, int b){
            return a + b;
        }
        __declspec(dllexport) const char* get_message(){
            return "hello world";
        }
    }
    ```

---

## fields

<h3 markdown>Suffix<span class="API-type"> : "dll" | "so" | "dylib" </span></h3>

The extension thats used for libraries that are dynamically linked for the current operating system.

## functions

<h3 markdown>DlOpen<span class="API-type"> -> ForeignLibrary </span></h3>
```luau
ffi.DlOpen(path: string) : ForeignLibrary
```

Opens a foreign library.