# Koji

[Getting started](doc/getting-started.md) | [Documentation](doc/README.md) | [Contributing](CONTRIBUTING.md)

> [!WARNING]
> Koji is in an early stage of development: expect breaking changes and unfinished features. It's not ready for production use.

**Koji** is a strongly and statically typed programming language designed to be simple, readable, and safe.

---

## Why Koji?

Koji was created with the belief that a programming language can be simple and **readable** without compromising safety and performance.

Key principles:

-   **Strong, static, and clear typing**: Missing values and failures are part of the types, so the compiler won't let you forget them. Bugs that would show up in production show up while you write.
-   **Consistent and readable syntax**: Changes are always visible and all code follows one style, so code written by someone else reads as easily as your own.
-   **Native execution with real performance**: Programs are single native executables, with no runtime to install and no garbage collector pausing them.

The goal is to provide a language that any developer can quickly learn and use confidently in real-world applications.

---

## Getting Started

Download the package of your platform from the [releases](https://github.com/koji-language/koji/releases) (Linux and macOS on x86-64 and arm64, Windows on x86-64), or build Koji from this repository: it needs nothing but `gzip` (PowerShell on Windows).

```sh
bootstrap/build.sh           # bootstrap\build.cmd on Windows
build/kojic run examples/hello.kj
```

The [Getting Started](doc/getting-started.md) guide walks through your first program and every command; [CHANGELOG.md](CHANGELOG.md) says what each version brings. For Visual Studio Code, install the extension [Koji](https://marketplace.visualstudio.com/items?itemName=koji-language.koji) (also on [Open VSX](https://open-vsx.org/extension/koji-language/koji)).

---

## Contributing

Ideas, suggestions and contributions are welcome. See the [contributing guide](CONTRIBUTING.md). To report a vulnerability, see [SECURITY.md](SECURITY.md).

---

## License

Koji is licensed under the [Apache License 2.0 with LLVM Exceptions](LICENSE): the programs you
write in Koji are yours, under any license, and the compiled programs, though the runtime and the
standard library of Koji are built into them, need not carry the license of Koji. [NOTICE](NOTICE)
names the data of others that the standard library includes, under their own licenses.
