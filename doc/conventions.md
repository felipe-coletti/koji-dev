# Conventions

`kojic fmt` writes code in this style: the spaces and the indentation, the quotes, the blank lines it can decide alone (see below). `kojic fmt --check` lists the files that are not in it, for a check in CI. The names, the types written and the order of the code are left to the writer.

-   Variables and functions use `camelCase`: `userName`, `parseAge`.
-   Types and variants use `PascalCase`: `Person`, `FileError`, `NotFound`.
-   Source files use `snake_case`: `hello_world.kj`, `db_connection.kj`.
-   Directories and documents use `kebab-case`: `my-project`, `test-cases`, `getting-started.md`.
-   Parentheses are required around conditions (`if (x > 0)`, `while (running)`, `match (value)`) and in function calls.
-   Strings can use single (`'`) or double (`"`) quotes, but **the convention is to prefer single quotes**. Backticks are for [interpolation](string-interpolation.md).
-   Imports are written at the top of the file.
-   A variable is annotated only when its type is not evident from its value: `immut person = Person.create('Ana')`, but `immut person: Person = { name: 'Ana', age: 30 }` (an object literal needs the type).
-   Variables are `immut` unless they need to change.
-   A test has a short name, a few words that say what it checks: `assert_shows_both_sides`, `lsp_shows_documentation`. The file it is in gives the context (`ok test/compiler.kj: fmt_and_test_skip_links`), so the name does not repeat it, and what the name cannot say goes in a comment above the test.
-   A blank line separates statements of different kinds: declarations, assignments, calls of different functions, `return`, and blocks (`if`, `for`, `while`, `match`). Consecutive statements of the same kind, such as a few declarations or several `print` calls, stay together. Functions, types and multi-line statements are always separated from their neighbors, and a comment on its own line goes with the statement below it:

    ```koji
    function factorial(x: int): int {
        if (x <= 1) { return 1 }

        return x * factorial(x - 1)
    }

    mut count = 0
    immut name = 'Ana'

    count += 1

    # Show the result.
    print(name)
    print(count)
    ```

-   Special cases come first, with an early `return` (or `break` and `continue` in a loop), so the main code is not nested inside `if` and `else`:

    ```koji
    function describe(age: int): string {
        if (age < 0) { return 'invalid' }

        if (age < 18) { return 'minor' }

        return 'adult'
    }
    ```

-   A comment after code on the same line is separated from it by exactly one space. Comments are not aligned into columns:

    ```koji
    immut count = 0 # number of items
    immut total = 0.0 # sum of the prices
    ```

-   A file ends with exactly one line break: the last line is terminated, and no blank lines follow it.

## Numbers

The rule: simple calculations use `decimal`; complex calculations, the ones that need speed, use `float`.

-   `decimal` is for simple calculations: money, measures, percentages, quantities, and data read from text or JSON. It is the type of a literal like `1.5`, and the one the standard library uses (time in seconds, the numbers of JSON, `math.pi`).
-   `float` is for complex calculations, where the speed of the processor matters more than base 10: graph algorithms, simulations, science, statistics on large data, graphics and geometry. It is created explicitly, with `float(x)` or a literal in hexadecimal (`0x1.8p1`), and its values are shown as they are stored.
-   `int` is for counts, positions and amounts in a smallest unit (cents, milliseconds).
