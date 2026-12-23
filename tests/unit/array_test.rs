use super::*;
use crate::lexer::Lexer;
use crate::parser::Parser;

fn eval_code(input: &str) -> (Object, Vec<String>) {
    let lexer = Lexer::new(input);
    let mut parser = Parser::new(lexer);
    let program = parser.parse_program();
    assert!(
        parser.errors.is_empty(),
        "Parser errors: {:?}",
        parser.errors
    );

    let env = Rc::new(RefCell::new(Environment::new()));
    let mut evaluator = Evaluator::new();
    let result = evaluator.eval_program(&program, &env);
    (result, evaluator.stdout)
}

fn assert_runtime_error_contains(input: &str, expected_substr: &str) {
    let (res, _) = eval_code(input);
    match res {
        Object::Error(msg) => assert!(
            msg.contains(expected_substr),
            "Expected error containing '{}', got '{}'",
            expected_substr,
            msg
        ),
        other => panic!(
            "Expected runtime error containing '{}', got {:?}",
            expected_substr, other
        ),
    }
}

// =========================================================================
// 1. Definition, Empty Arrays, and Multi-Type Support
// =========================================================================

#[test]
fn test_array_definition_all_primitive_types() {
    let input = "
        let ints: int = [10, 20, 30];
        let floats: float = [1.5, 2.5, 3.5];
        let strs: str = [\"mohamed\", \"ahmed\"];
        let bools: bool = [true, false, true];
        print(ints);
        print(floats);
        print(strs);
        print(bools);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(
        stdout,
        vec![
            "[10, 20, 30]",
            "[1.5, 2.5, 3.5]",
            "[mohamed, ahmed]",
            "[true, false, true]"
        ]
    );
}

#[test]
fn test_empty_array_adopts_declared_type_and_enforces_it() {
    let input = "
        let empty: int = [];
        empty.add(42);
        print(empty);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(stdout, vec!["[42]"]);

    assert_runtime_error_contains(
        "let empty: int = []; empty.add(\"wrong\");",
        "Type mismatch",
    );
}

#[test]
fn test_array_homogeneous_type_enforcement() {
    assert_runtime_error_contains("let bad: int = [1, \"two\", 3];", "Type mismatch");
    assert_runtime_error_contains("let bad: int = [1, 2.5, 3];", "Type mismatch");
    assert_runtime_error_contains("let wrong: str = [1, 2, 3];", "Type mismatch");
    assert_runtime_error_contains("let wrong: bool = [\"true\"];", "Type mismatch");
}

// =========================================================================
// 2. Indexing & Boundary Conditions
// =========================================================================

#[test]
fn test_array_indexing_valid_and_boundaries() {
    let input = "
        let arr: int = [10, 20, 30, 40];
        print(arr[0]);
        print(arr[3]);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(stdout, vec!["10", "40"]);

    assert_runtime_error_contains("let arr: int = [10, 20]; arr[-1];", "Index out of bounds");
    assert_runtime_error_contains("let arr: int = [10, 20]; arr[2];", "Index out of bounds");
    assert_runtime_error_contains("let arr: int = []; arr[0];", "Index out of bounds");
    assert_runtime_error_contains("let arr: int = [10]; arr[\"0\"];", "not supported");
}

// =========================================================================
// 3. Method: add() — Append, Insert at Boundaries, Errors
// =========================================================================

#[test]
fn test_array_add_append_and_insert_boundaries() {
    let input = "
        let arr: int = [20, 40];
        arr.add(0, 10);
        arr.add(2, 30);
        arr.add(4, 50);
        arr.add(60);
        print(arr);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(stdout, vec!["[10, 20, 30, 40, 50, 60]"]);
}

#[test]
fn test_array_add_error_cases() {
    assert_runtime_error_contains("let a: int = [1, 2]; a.add(\"x\");", "Type mismatch");
    assert_runtime_error_contains("let a: int = [1, 2]; a.add(0, \"x\");", "Type mismatch");
    assert_runtime_error_contains("let a: int = [1, 2]; a.add(-1, 9);", "Index out of bounds");
    assert_runtime_error_contains("let a: int = [1, 2]; a.add(3, 9);", "Index out of bounds");
    assert_runtime_error_contains("let a: int = [1, 2]; a.add();", "Invalid arguments");
}

// =========================================================================
// 4. Method: delete() — Value, Indexed, Duplicates, Errors
// =========================================================================

#[test]
fn test_array_delete_removes_first_duplicate_and_indexed() {
    let input = "
        let arr: int = [1, 2, 3, 2, 4];
        arr.delete(2);
        print(arr);
        arr.delete(2, 2);
        print(arr);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(stdout, vec!["[1, 3, 2, 4]", "[1, 3, 4]"]);
}

#[test]
fn test_array_delete_error_cases() {
    assert_runtime_error_contains("let a: int = [1, 2]; a.delete(99);", "not found");
    assert_runtime_error_contains("let a: int = [1, 2]; a.delete(\"1\");", "Type mismatch");
    assert_runtime_error_contains("let a: int = [1, 2]; a.delete(0, 99);", "Value mismatch");
    assert_runtime_error_contains("let a: int = [1, 2]; a.delete(5, 1);", "Index out of bounds");
    assert_runtime_error_contains("let a: int = []; a.delete(1);", "not found");
}

// =========================================================================
// 5. Methods: reverse() & sort() — All Types + Edge Cases
// =========================================================================

#[test]
fn test_array_reverse_edge_cases() {
    let input = "
        let empty: int = [];
        empty.reverse();
        print(empty);

        let single: int = [7];
        single.reverse();
        print(single);

        let nums: int = [1, 2, 3, 4];
        nums.reverse();
        print(nums);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(stdout, vec!["[]", "[7]", "[4, 3, 2, 1]"]);

    assert_runtime_error_contains("let a: int = [1]; a.reverse(1);", "no arguments");
}

#[test]
fn test_array_sort_all_types_and_edge_cases() {
    let input = "
        let empty: int = [];
        empty.sort();
        print(empty);

        let nums: int = [5, -3, 0, 5, 2, -10];
        nums.sort();
        print(nums);

        let floats: float = [3.5, 1.2, 2.8, 1.2];
        floats.sort();
        print(floats);

        let words: str = [\"zebra\", \"apple\", \"mango\"];
        words.sort();
        print(words);

        let flags: bool = [true, false, true, false];
        flags.sort();
        print(flags);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(
        stdout,
        vec![
            "[]",
            "[-10, -3, 0, 2, 5, 5]",
            "[1.2, 1.2, 2.8, 3.5]",
            "[apple, mango, zebra]",
            "[false, false, true, true]"
        ]
    );

    assert_runtime_error_contains("let a: int = [1]; a.sort(1);", "no arguments");
}

// =========================================================================
// 6. Concatenation (+) & Equality (== / !=)
// =========================================================================

#[test]
fn test_array_concatenation_does_not_mutate_operands() {
    let input = "
        let a: int = [1, 2];
        let b: int = [3, 4];
        let c: int = a + b;
        print(a);
        print(b);
        print(c);
        print(a == b);
        print(a != b);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(
        stdout,
        vec!["[1, 2]", "[3, 4]", "[1, 2, 3, 4]", "false", "true"]
    );

    assert_runtime_error_contains(
        "let a: int = [1]; let b: str = [\"x\"]; let c: int = a + b;",
        "Type mismatch",
    );
}

// =========================================================================
// 7. Slicing & Strided Step Slicing
// =========================================================================

#[test]
fn test_array_slicing_valid_and_edge_cases() {
    let input = "
        let arr: int = [0, 1, 2, 3, 4, 5, 6];
        print(arr[2:2]);
        print(arr[1:4]);
        print(arr[0:6, 2]);
        print(arr[0:6, 10]);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(stdout, vec!["[2]", "[1, 2, 3, 4]", "[0, 2, 4, 6]", "[0]"]);
}

#[test]
fn test_array_slicing_error_cases() {
    assert_runtime_error_contains("let a: int = [1, 2, 3]; a[2:1];", "Slice out of bounds");
    assert_runtime_error_contains("let a: int = [1, 2, 3]; a[-1:1];", "Slice out of bounds");
    assert_runtime_error_contains("let a: int = [1, 2, 3]; a[0:5];", "Slice out of bounds");
    assert_runtime_error_contains("let a: int = [1, 2, 3]; a[0:2, 0];", "must be positive");
    assert_runtime_error_contains("let a: int = [1, 2, 3]; a[0:2, -1];", "must be positive");
    assert_runtime_error_contains("let a: int = [1, 2, 3]; a[0:2, \"2\"];", "must be int");
}
