use super::*;
use crate::lexer::Lexer;
use crate::parser::Parser;

fn test_eval(input: &str) -> (Object, Vec<String>) {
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
fn test_variables_and_arithmetic() {
    let input = "
        let a: int = 10;
        let b: int = 20;
        let sum: int = a + b * 2;
    ";
    let (res, _) = test_eval(input);
    assert_eq!(res, Object::Integer(50));
}

#[test]
fn test_strings_and_builtins() {
    let input = "
        let greeting: str = \"Hello, \" + \"Nouva!\";
        print(greeting);
    ";
    let (_, stdout) = test_eval(input);
    assert_eq!(stdout, vec!["Hello, Nouva!"]);
}

#[test]
fn test_functions_and_returns() {
    let input = "
        fun multiply(x: int, y: int) -> int {
            return x * y;
        }
        let res: int = multiply(6, 7);
    ";
    let (res, _) = test_eval(input);
    assert_eq!(res, Object::Integer(42));
}

#[test]
fn test_if_else_control_flow() {
    let input = "
        let age: int = 18;
        if age >= 18 {
            print(\"Adult\");
        } else {
            print(\"Minor\");
        }
    ";
    let (_, stdout) = test_eval(input);
    assert_eq!(stdout, vec!["Adult"]);
}

#[test]
fn test_loops_while_and_for() {
    let input = "
        let mut_sum: int = 0;
        for i in 1 to 5 {
            mut_sum += i;
        }
        print(mut_sum);
    ";
    let (_, stdout) = test_eval(input);
    assert_eq!(stdout, vec!["15"]);
}

#[test]
fn test_type_checking_error() {
    let input = "let x: int = \"hello\";";
    let (res, _) = test_eval(input);
    match res {
        Object::Error(msg) => assert!(msg.contains("Type mismatch")),
        other => panic!("Expected type error, got {:?}", other),
    }
}
