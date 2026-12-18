# Snippets

Type the prefix and pick the snippet from the completion menu. Aztec snippets use aztec-nr v6 syntax.

| Name | Prefixes | Inserts |
|---|---|---|
| Function | `fn` | Define a function |
| Public Function | `pubfn`, `pfn` | Define a public function |
| Main Function | `main` | Define the main entry point |
| Test Function | `test` | Define a test function |
| Struct | `struct` | Define a struct |
| Impl Block | `impl` | Define an impl block |
| Trait | `trait` | Define a trait |
| Let Binding | `let` | Immutable variable binding |
| Let Mut Binding | `letm`, `letmut` | Mutable variable binding |
| For Loop | `for` | For loop with range |
| If | `if` | If statement |
| If Else | `ife`, `ifelse` | If-else statement |
| Assert | `assert` | Assert statement |
| Assert Eq | `asserteq`, `aeq` | assert_eq(left, right) |
| Module | `mod` | Module declaration |
| Use Import | `use` | Use import |
| Global | `global` | Global constant |
| Unconstrained Function | `unconstrained`, `ufn` | Unconstrained function (no circuit constraints) |
| Comptime Function | `comptime`, `ctfn` | Compile-time function |
| Type Alias | `type` | Type alias |
| Test Should Fail | `testfail` | Test that must fail with a message |
| Aztec Contract | `contract`, `azteccontract` | Aztec contract skeleton (aztec-nr v6) |
| Aztec Private Function | `privfn`, `aztecpriv` | #[external("private")] function |
| Aztec Public Function | `pubfnaz`, `aztecpub` | #[external("public")] function |
| Aztec Utility Function | `utilfn`, `aztecutil` | #[external("utility")] unconstrained function (off-chain reads) |
| Aztec Initializer | `aztecinit`, `constructor` | Initializer (constructor) |
| Aztec Internal Function | `aztecinternal`, `internalfn` | #[internal] function, callable only from inside the contract |
| Aztec Only Self Function | `azteconlyself`, `onlyself` | External function that only this contract may call |
| Aztec View Function | `aztecview`, `viewfn` | Read-only external function |
| Aztec Storage Struct | `aztecstorage`, `storage` | #[storage] struct |
| Aztec Map Storage Field | `aztecmap` | Map storage field |
| Aztec Note Struct | `aztecnote`, `note` | #[note] struct |
| Aztec Event | `aztecevent`, `event` | #[event] struct |
| Aztec Macros Import | `aztecmacros`, `useaztecmacros` | Import the common aztec-nr macros |
| Aztec State Vars Import | `aztecstate`, `aztecstorageimport` | Import aztec-nr state variables |
| Aztec Address Import | `aztecaddress`, `useaztec` | Import AztecAddress |
| Aztec Msg Sender | `msgsender` | Caller of the current function |

## Syntax changes from older Aztec versions

| Older aztec-nr | Current (v6) |
|---|---|
| `contract Foo {` | `#[aztec]` + `pub contract Foo {` with `use aztec::macros::aztec;` |
| `#[aztec(private)]` | `#[external("private")]` |
| `#[aztec(public)]` | `#[external("public")]` |
| unconstrained getters | `#[external("utility")] unconstrained fn` |
| `#[aztec(internal)]` | `#[only_self]` on an external fn, or `#[internal("private"/"public")]` for in-contract helpers |
| `#[aztec(storage)]`, `#[aztec(note)]`, `#[aztec(event)]` | `#[storage]`, `#[note]`, `#[event]` |
| `use dep::aztec::prelude::{...}` | `use aztec::{macros::..., state_vars::..., protocol::address::AztecAddress}` |
| `context.msg_sender()` | `self.msg_sender()` |
| `storage.x` | `self.storage.x` |
| `constrain x;` | `assert(x);` |
