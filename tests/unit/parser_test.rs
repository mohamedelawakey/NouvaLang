use super::*;

fn parse_code(code: &str) -> (Program, Vec<String>) {
    let lexer = Lexer::new(code);
    let mut parser = Parser::new(lexer);
    let program = parser.parse_program();
    (program, parser.errors)
}

#[test]
fn test_variable_declarations() {
    let code = "let age: int = 25;
let name: str = \"Mohamed\";
let is_student: bool = true;";
    let (program, errors) = parse_code(code);

    assert!(errors.is_empty(), "Parser errors: {:?}", errors);
    assert_eq!(program.statement.len(), 3);

    assert_eq!(
        program.statement[0],
        Stmt::Let {
            name: "age".to_string(),
            var_type: "int".to_string(),
            value: Expr::IntLiteral(25),
        }
    );

    assert_eq!(
        program.statement[1],
        Stmt::Let {
            name: "name".to_string(),
            var_type: "str".to_string(),
            value: Expr::StringLiteral("Mohamed".to_string()),
        }
    );

    assert_eq!(
        program.statement[2],
        Stmt::Let {
            name: "is_student".to_string(),
            var_type: "bool".to_string(),
            value: Expr::BooleanLiteral(true),
        }
    );
}

#[test]
fn test_function_declaration() {
    let code = "fun add(a: int, b: int) -> int { return a + b; }";
    let (program, errors) = parse_code(code);

    assert!(errors.is_empty(), "Parser errors: {:?}", errors);
    assert_eq!(program.statement.len(), 1);

    assert_eq!(
        program.statement[0],
        Stmt::Function {
            name: "add".to_string(),
            parameters: vec![
                Parameter {
                    name: "a".to_string(),
                    var_type: "int".to_string(),
                },
                Parameter {
                    name: "b".to_string(),
                    var_type: "int".to_string(),
                },
            ],
            return_type: "int".to_string(),
            body: vec![Stmt::Return {
                value: Expr::Infix {
                    left: Box::new(Expr::Identifier("a".to_string())),
                    operator: "+".to_string(),
                    right: Box::new(Expr::Identifier("b".to_string())),
                }
            }],
        }
    );
}

#[test]
fn test_function_call_and_print() {
    let code = "print(\"Hello, World!\");
add(5, 10);";
    let (program, errors) = parse_code(code);

    assert!(errors.is_empty(), "Parser errors: {:?}", errors);
    assert_eq!(program.statement.len(), 2);

    assert_eq!(
        program.statement[0],
        Stmt::Expression(Expr::Call {
            function: Box::new(Expr::Identifier("print".to_string())),
            arguments: vec![Expr::StringLiteral("Hello, World!".to_string())],
        })
    );

    assert_eq!(
        program.statement[1],
        Stmt::Expression(Expr::Call {
            function: Box::new(Expr::Identifier("add".to_string())),
            arguments: vec![Expr::IntLiteral(5), Expr::IntLiteral(10)],
        })
    );
}

#[test]
fn test_if_else_statement() {
    let code = "if age >= 18 { print(\"Adult\"); } else { print(\"Minor\"); }";
    let (program, errors) = parse_code(code);

    assert!(errors.is_empty(), "Parser errors: {:?}", errors);
    assert_eq!(program.statement.len(), 1);

    assert_eq!(
        program.statement[0],
        Stmt::If {
            condition: Expr::Infix {
                left: Box::new(Expr::Identifier("age".to_string())),
                operator: ">=".to_string(),
                right: Box::new(Expr::IntLiteral(18)),
            },
            consequence: vec![Stmt::Expression(Expr::Call {
                function: Box::new(Expr::Identifier("print".to_string())),
                arguments: vec![Expr::StringLiteral("Adult".to_string())],
            })],
            alternative: Some(vec![Stmt::Expression(Expr::Call {
                function: Box::new(Expr::Identifier("print".to_string())),
                arguments: vec![Expr::StringLiteral("Minor".to_string())],
            })]),
        }
    );
}

#[test]
fn test_while_and_for_loops() {
    let code = "while count < 10 { count += 1; }
for i in 0 to 10 { print(i); }";
    let (program, errors) = parse_code(code);

    assert!(errors.is_empty(), "Parser errors: {:?}", errors);
    assert_eq!(program.statement.len(), 2);

    assert_eq!(
        program.statement[0],
        Stmt::While {
            condition: Expr::Infix {
                left: Box::new(Expr::Identifier("count".to_string())),
                operator: "<".to_string(),
                right: Box::new(Expr::IntLiteral(10)),
            },
            body: vec![Stmt::Expression(Expr::Infix {
                left: Box::new(Expr::Identifier("count".to_string())),
                operator: "+=".to_string(),
                right: Box::new(Expr::IntLiteral(1)),
            })],
        }
    );

    assert_eq!(
        program.statement[1],
        Stmt::For {
            identifier: "i".to_string(),
            start_value: Expr::IntLiteral(0),
            end_value: Expr::IntLiteral(10),
            body: vec![Stmt::Expression(Expr::Call {
                function: Box::new(Expr::Identifier("print".to_string())),
                arguments: vec![Expr::Identifier("i".to_string())],
            })],
        }
    );
}

#[test]
fn test_operator_precedence_and_expressions() {
    let code = "let res: int = 2 + 3 * 4 ^ 2;";
    let (program, errors) = parse_code(code);

    assert!(errors.is_empty(), "Parser errors: {:?}", errors);
    assert_eq!(program.statement.len(), 1);

    assert_eq!(
        program.statement[0],
        Stmt::Let {
            name: "res".to_string(),
            var_type: "int".to_string(),
            value: Expr::Infix {
                left: Box::new(Expr::IntLiteral(2)),
                operator: "+".to_string(),
                right: Box::new(Expr::Infix {
                    left: Box::new(Expr::IntLiteral(3)),
                    operator: "*".to_string(),
                    right: Box::new(Expr::Infix {
                        left: Box::new(Expr::IntLiteral(4)),
                        operator: "^".to_string(),
                        right: Box::new(Expr::IntLiteral(2)),
                    }),
                }),
            },
        }
    );
}
