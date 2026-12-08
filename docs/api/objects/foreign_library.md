---
icon: octicons/file-16
---

<h1 class = "API-header" markdown> 
<span class="API-icon" markdown>:octicons-file-24:</span> 
ForeignLibrary
</h1>
An object representing a foreign library (.dll, .so & .dylib files) using the C ABI.

---

## properties

<h3 markdown>Defined<span class="API-type"> : boolean</span></h3>

If any definitions have been defined for this library.

---

## methods

<h3 markdown>Define<span class="API-type"> -> ForeignLibrary </span></h3>
```luau
File:Define(
    name: string,
    args: {FfiArg},
    returns: FfiType?
): buffer
```
Defines a function within the library.

---

## metamethods

<h3 markdown>__index<span class="API-type"> -> unknown </span></h3>

Returns a function which calls the corresponding C function, as a luau function.

## types

<h3 markdown> FfiArg </h3>
```luau
type FfiArg = "int" | "uint" | "char" | "uchar" | "long" | "longlong" | "ulong" | "float" | "double" | "string"
```

<h3 markdown> FfiType </h3>
```luau
type FfiType = FfiArg | "void"
```
