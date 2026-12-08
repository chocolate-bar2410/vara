---
icon: octicons/globe-16
---

<h1 class = "API-header" markdown> 
<span class="API-icon" markdown>:octicons-globe-24:</span> 
net
</h1>
Vara's library for networking and creating http clients.

!!! warning
    This feature cannot be used until you enable [permissions.net](../../cli/configuration.md#permissionsnet)

---

## functions

<h3 markdown>HttpClient<span class="API-type"> -> HttpClient </span></h3>
```luau
net.HttpClient = function() : HttpClient
```
Creates a HTTP client.

<h3 markdown>HttpRequest<span class="API-type"> -> HttpRequest </span></h3>
```luau
net.HttpRequest = function(url: string) : HttpRequest
```
Creates a HTTP client.