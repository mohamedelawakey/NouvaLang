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

#[test]
fn test_array_definition_and_indexing() {
    let input = "
        let arr: int = [10, 20, 30, 40];
        print(arr);
        print(arr[0]);
        print(arr[3]);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(stdout, vec!["[10, 20, 30, 40]", "10", "40"]);
}

#[test]
fn test_array_type_enforcement() {
    let (res, _) = eval_code("let bad: int = [1, \"two\", 3];");
    assert!(matches!(res, Object::Error(msg) if msg.contains("Type mismatch")));

    let (res2, _) = eval_code("let wrong: str = [1, 2, 3];");
    assert!(matches!(res2, Object::Error(msg) if msg.contains("Type mismatch")));
}

#[test]
fn test_array_add_and_delete() {
    let input = "
        let arr: int = [1, 2, 4];
        arr.add(5);
        arr.add(2, 3);
        print(arr);
        arr.delete(1);
        arr.delete(1, 3);
        print(arr);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(stdout, vec!["[1, 2, 3, 4, 5]", "[2, 4, 5]"]);
}

#[test]
fn test_array_reverse_and_sort() {
    let input = "
        let nums: int = [5, 1, 4, 2, 3];
        nums.sort();
        print(nums);
        nums.reverse();
        print(nums);
        let words: str = [\"zebra\", \"apple\", \"mango\"];
        words.sort();
        print(words);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(
        stdout,
        vec![
            "[1, 2, 3, 4, 5]",
            "[5, 4, 3, 2, 1]",
            "[apple, mango, zebra]"
        ]
    );
}

#[test]
fn test_array_concatenation() {
    let input = "
        let a: int = [1, 2];
        let b: int = [3, 4];
        let c: int = a + b;
        print(c);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(stdout, vec!["[1, 2, 3, 4]"]);

    let (err, _) = eval_code("let a: int = [1, 2]; let b: str = [\"x\"]; let c: int = a + b;");
    assert!(matches!(err, Object::Error(msg) if msg.contains("Type mismatch")));
}

#[test]
fn test_array_slicing_and_step() {
    let input = "
        let arr: int = [0, 1, 2, 3, 4, 5, 6];
        print(arr[1:4]);
        print(arr[0:6, 2]);
    ";
    let (_, stdout) = eval_code(input);
    assert_eq!(stdout, vec!["[1, 2, 3, 4]", "[0, 2, 4, 6]"]);
}
