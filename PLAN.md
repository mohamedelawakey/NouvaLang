# NouvaLang Development Plan & Roadmap 🗺️

This document tracks the technical evolution, completed architectural milestones, and future roadmap phases for the NouvaLang compiler and runtime engine.

---

## 🏆 Version 1.0.0 (v0.1.0 MVP) - ✅ COMPLETED

The first stable release of NouvaLang provides a complete, end-to-end interpreter pipeline implemented from scratch in pure Rust with zero external runtime dependencies.

### Completed Milestones

- [x] **Phase 1: Lexical Analysis (Lexer)**
  - [x] Full keyword, operator, and literal tokenization.
  - [x] Compound operators (`==`, `!=`, `>=`, `<=`, `+=`, `-=`, `*=`, `/=`, `%=`, `->`).
  - [x] Escape characters in string literals (`\n`, `\t`, `\"`, `\\`).
  - [x] Single-line `//` and multi-line `/* */` comments.

- [x] **Phase 2: Parsing (Parser)**
  - [x] Abstract Syntax Tree (AST) node definitions.
  - [x] Pratt Parser for mathematical, logical, and relational expressions with strict precedence.
  - [x] Variable and constant statements (`let`, `const`).
  - [x] Function declarations (`fun`) with typed parameters and explicit return signatures.
  - [x] Function call expressions (`print(...)`, `custom_func(...)`).
  - [x] Control flow branching (`if`, `else if`, `else`).
  - [x] Iterative loops (`while`, `for i in start to end`).
  - [x] Loop jump statements (`break`, `continue`).
  - [x] Inline ternary conditional operator (`? :`).
  - [x] Explicit type casting (`as`).

- [x] **Phase 3: Evaluation Engine (Runtime)**
  - [x] Runtime Object system (`int`, `float`, `str`, `bool`, `null`, `function`, `return`).
  - [x] Scoped memory environment with enclosed lexical scoping.
  - [x] Strict compile/runtime type enforcement for assignments and parameters.
  - [x] Full recursion and call-stack unwinding (Fibonacci, Factorial, Prime search algorithms).
  - [x] Variadic built-in `print(...)` function.

- [x] **Phase 4: CLI & Execution Toolchain**
  - [x] Standalone multi-platform binary compilation (Linux, Windows, macOS).
  - [x] Direct file interpretation (`nouva <file.nv>` / `nouva run <file.nv>`).
  - [x] Interactive Read-Eval-Print Loop (REPL).
  - [x] 21 automated unit tests passing with 100% test coverage across all subsystems.

---

## 🚀 Version 2.0.0 (v0.2.0) - ⏳ IN PLANNING & DESIGN

The goal of Version 2 is to expand NouvaLang into a fully-featured, production-ready language with high-performance collections (Arrays & Maps), flexible string literals, full boolean representation, a multi-file modular import system, line-accurate error diagnostics, and a modular standard package architecture.

---

### 📌 Milestone 1: Enhanced Lexer & Extended Literals

- [ ] **1.1 Extended Boolean System (4 Representations):**
  - [ ] Recognize `true` and `false` keywords as standard boolean values.
  - [ ] Support `1` and `0` as valid boolean literal representations in boolean contexts/assignments.
  - [ ] Strict type checking for boolean arrays and variables to enforce valid boolean states (`true`, `false`, `1`, `0`).

- [ ] **1.2 Unified String Literals (`"` and `'`):**
  - [ ] Support double-quoted strings (`"..."`) and single-quoted strings (`'...'`) identically.
  - [ ] Treat single characters (e.g., `'a'`) as standard `str` (no separate `char` type).
  - [ ] Maintain full escape sequence handling (`\n`, `\t`, `\'`, `\"`, `\\`) for both quote styles.

- [ ] **1.3 Source Location Tracking (Line & Column Numbers):**
  - [ ] Embed `line: usize` and `column: usize` coordinates in every emitted `Token`.
  - [ ] Propagate source code span metadata into AST nodes for downstream diagnostic reporting.

---

### 📌 Milestone 2: High-Performance Arrays (`[]`)

- [ ] **2.1 Array Definition & Type System:**
  - [ ] Typed array syntax: `let arr: int = [1, 2, 3, 4];` and `let arr: str = ["mohamed", 'ahmed'];`.
  - [ ] Array identifier recognition via brackets `[]`.
  - [ ] Homogeneous element type enforcement on array instantiation.

- [ ] **2.2 Array Method: `add` (Dynamic In-place Insertion):**
  - [ ] Single-argument mode: `arr.add(value)` -> Appends element to the end of the array.
  - [ ] Two-argument indexed mode: `arr.add(index, value)` -> Inserts element at the specified 0-based index.
  - [ ] Strict type verification ensuring the inserted value matches the array's declared type.

- [ ] **2.3 Array Method: `delete` (High-Speed Removal):**
  - [ ] Value-based removal: `arr.delete(value)` -> Searches and removes the target value with maximum runtime speed.
  - [ ] Indexed removal: `arr.delete(index, value)` -> Verifies and removes the value at index `index`.
  - [ ] Type validation preventing mismatched deletion queries.

- [ ] **2.4 Array Method: `reverse` (In-place Reversal):**
  - [ ] `arr.reverse()` -> Reverses the order of array elements in-place without altering internal string/value contents.

- [ ] **2.5 Array Method: `sort` (Ultra-Fast In-Place Sorting ⚡):**
  - [ ] `arr.sort()` -> Sorts array elements in-place in ascending order with blazing speed using Rust's optimized introsort / pattern-defeating quicksort (`pdqsort` in $O(N \log N)$).
  - [ ] Native support for sorting numbers (`int`, `float`), alphabetical strings (`str`), and boolean states.

- [ ] **2.6 Array Concatenation via Operator (`+`):**
  - [ ] Support `arr_1 + arr_2` to concatenate two arrays.
  - [ ] Strict runtime type matching: both arrays must share the exact same underlying type (e.g., `int + int`).

- [ ] **2.7 Slicing & Advanced Indexing Subsystem:**
  - [ ] Single-element access: `arr[index]` (0-based indexing).
  - [ ] Inclusive range slicing: `arr[start:end]` (e.g., `arr[0:5]` returns elements from index 0 through 5).
  - [ ] Strided step slicing: `arr[start:end, step]` (e.g., `arr[0:5, 2]` selects elements with a stride of 2).

---

### 📌 Milestone 3: Fast HashMaps / Dictionaries (`{}`)

- [ ] **3.1 Map Syntax & Generic Type Pairs:**
  - [ ] Bracket identifier `{}` for dictionary definitions.
  - [ ] Strict composite type annotations: `{KeyType:ValueType}` (e.g., `{str:str}`, `{str:int}`, `{int:str}`, `{bool:int}`).
  - [ ] High-performance $O(1)$ lookup and dynamic insertion backend.

- [ ] **3.2 Map Method: `insert` (Ordered Insertion):**
  - [ ] Standard mode: `the_map.insert(key, value)` -> Appends key-value pair to the end of the dictionary.
  - [ ] Positional mode: `the_map.insert(index, key, value)` -> Inserts key-value pair at the specified index position.
  - [ ] Strict key and value type verification.

- [ ] **3.3 Map Method: `remove` (High-Speed Deletion):**
  - [ ] Key-Value removal: `the_map.remove(key, value)` -> Instantly removes the corresponding pair.
  - [ ] Indexed removal: `the_map.remove(index, key, value)` -> Removes pair at the target index.

- [ ] **3.4 Map Method: `sort` (Ultra-Fast Key Sorting ⚡):**
  - [ ] `the_map.sort()` -> Sorts the dictionary entries by key in ascending order with maximum performance ($O(N \log N)$), ensuring consistent and lightning-fast traversal.

- [ ] **3.5 Bidirectional Lookup (Two-Way Indexing):**
  - [ ] Forward Key Lookup: `the_map["key"][0]` -> Returns the associated value.
  - [ ] Reverse Value Lookup: `the_map["value"][0]` -> Returns the associated key.

- [ ] **3.6 Map Helper Methods:**
  - [ ] `the_map.keys()` -> Returns an array containing all dictionary keys.
  - [ ] `the_map.values()` -> Returns an array containing all dictionary values.

---

### 📌 Milestone 4: Module Import & Package Architecture

- [ ] **4.1 Modular Import System (`from ... import ...`):**
  - [ ] Direct file imports: `from example_1 import addition`.
  - [ ] Deeply nested folder imports: `from ex1.ex.example_1 import addition`.
  - [ ] Automatic file path resolution converting dot notation (`.`) to OS-native directory separators.

- [ ] **4.2 Universal Package Wildcard Import (`import *`):**
  - [ ] Load and expose all built-in standard library packages into the global environment scope.
  - [ ] Namespaced invocation for standard packages: `let result: int = math.sum(10, 20, 30);`.

---

### 📌 Milestone 5: Native Rust Standard Library Expansion (`src/packages/` Submodules)

- [ ] **5.1 Modular File-Per-Function Package Hierarchy in Pure Rust:**
  - [ ] Structure the built-in standard library inside `src/packages/` as native Rust modules (`.rs`) for maximum execution speed, with separate dedicated files per function:
    - [ ] `src/packages/math/`: Separate Rust files per function (`mod.rs`, `sum.rs`, `min.rs`, `max.rs`, `sqrt.rs`, `abs.rs`).
    - [ ] `src/packages/string/`: Separate Rust files per function (`mod.rs`, `upper.rs`, `lower.rs`, `split.rs`).
    - [ ] `src/packages/io/`: High-performance terminal reading (`mod.rs`, `input.rs`).
    - [ ] `src/packages/core/`: Core runtime utilities (`mod.rs`, `len.rs`).

- [ ] **5.2 Core Universal `len` Function (Native Rust Speed):**
  - [ ] Direct $O(1)$ length retrieval written in Rust for:
    - [ ] String character count (`len(str)`).
    - [ ] Array element count (`len(array)`).
    - [ ] Map key-value pair count (`len(map)`).

- [ ] **5.3 Interactive Terminal `input` Function (Native Rust I/O):**
  - [ ] Fast zero-copy user console reading in Rust, returning an `Object::String`.

---

### 📌 Milestone 6: Precision Error Diagnostics & Type Enforcement

- [ ] **6.1 Multi-Stage Error Diagnostics:**
  - [ ] **Lexical Errors:** Unknown characters, unterminated strings with line/col pointers.
  - [ ] **Syntax Errors:** Visual code context indicators showing expected vs received tokens.
  - [ ] **Type Mismatch Errors:** Clear type discrepancy diagnostics on variable assignments, function calls, and array/map operations.
  - [ ] **Runtime Errors:** Division by zero, index out of bounds, and unresolved identifier reporting with file location.

- [ ] **6.2 Strict Type Declaration Enforcement (No Type Inference):**
  - [ ] Maintain strict explicit type declaration on all variables (`let var: type = value;`) to preserve fast compilation and strict type safety.

---

### 📌 Milestone 7: Comprehensive Test Suite & Benchmarking

- [ ] **7.1 Unit Testing:**
  - [ ] Array tests (Instantiation, `add`, `delete`, `reverse`, `+` concatenation, and strided slicing).
  - [ ] Map tests (Instantiation, `insert`, `remove`, bidirectional access, `keys()`, `values()`).
  - [ ] Boolean representation tests (`true`, `false`, `0`, `1`).
  - [ ] Module import tests (local files, nested folders, `import *`).
  - [ ] Standard library tests (`math`, `string`, `len`, `input`).
  - [ ] Error diagnostic reporting tests.

---

### 📌 Milestone 8: Ultra-Performance & Engine Optimizations (Maximum Speed ⚡)

- [ ] **8.1 Loop Acceleration & Zero-Allocation Iterators:**
  - [ ] Optimize `while` and `for` execution loops by reusing lexical environment memory scopes instead of allocating new nested environments on every single loop iteration.
  - [ ] In-place integer range stepping for `for i in start to end` with zero heap allocations.

- [ ] **8.2 High-Speed Vector & HashMap Operations:**
  - [ ] Implement array operations (`add`, `delete`, `reverse`, slicing) directly on contiguous Rust `Vec<Object>` with pre-allocated capacities to eliminate reallocations.
  - [ ] Utilize high-speed hashing algorithms (`FxHash` / `AHash`) for Dictionary lookups to ensure instantaneous $O(1)$ key and reverse-value resolutions.

- [ ] **8.3 Memory Footprint & Cloning Minimization:**
  - [ ] Pass AST node references (`&Expr`, `&Stmt`) and use shallow borrowing (`Rc<RefCell<...>>`) to avoid redundant memory copies during statement evaluation and expression evaluation.
  - [ ] Fast path evaluation for primitive arithmetic and logical operations without intermediate boxing.
