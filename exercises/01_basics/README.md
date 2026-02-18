# WASN vs microservices

"...

This special flavor of loose coupling has one major advantage that e.g. microservices don’t have: WebAssembly’s Virtual Machine. Since WebAssembly always runs within a host environment, many responsibilities are shifted to the host runtime. WIT interfaces exported by components are transport agnostic, meaning a component you import might be statically linked into your executable, dynamically linked at runtime, or even provided over the network. All without a single change to your code.

Combined with core WebAssembly’s typed, structured nature, host runtimes can dynamically optimize your application based on the “in-vivo” deployment situation.

..."
