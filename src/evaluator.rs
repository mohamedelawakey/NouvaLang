use std::cell::RefCell;
use std::rc::Rc;

use crate::ast::{Expr, Program, Stmt};
use crate::object::{Environment, Object};

pub struct Evaluator {
    pub stdout: Vec<String>,
}

impl Evaluator {
    pub fn new() -> Self {
        Evaluator { stdout: Vec::new() }
    }

    pub fn eval_program(&mut self, program: &Program, env: &Rc<RefCell<Environment>>) -> Object {
        let mut result = Object::Null;

        for stmt in &program.statement {
            result = self.eval_statement(stmt, env);

            match result {
                Object::ReturnValue(val) => return *val,
                Object::Error(_) => return result,
                _ => {}
            }
        }

        result
    }

    pub fn eval_statement(&mut self, stmt: &Stmt, env: &Rc<RefCell<Environment>>) -> Object {
        match stmt {
            Stmt::Let {
                name,
                var_type,
                value,
            } => {
                let val = self.eval_expression(value, env);
                if self.is_error(&val) {
                    return val;
                }

                let val = match self.check_binding_type(val, var_type, name, "variable") {
                    Ok(v) => v,
                    Err(e) => return Object::Error(e),
                };

                match env
                    .borrow_mut()
                    .define(name.clone(), val, var_type.clone(), false)
                {
                    Ok(v) => v,
                    Err(e) => Object::Error(e),
                }
            }
            Stmt::Const {
                name,
                var_type,
                value,
            } => {
                let val = self.eval_expression(value, env);
                if self.is_error(&val) {
                    return val;
                }

                let val = match self.check_binding_type(val, var_type, name, "const") {
                    Ok(v) => v,
                    Err(e) => return Object::Error(e),
                };

                match env
                    .borrow_mut()
                    .define(name.clone(), val, var_type.clone(), true)
                {
                    Ok(v) => v,
                    Err(e) => Object::Error(e),
                }
            }
            Stmt::Return { value } => {
                let val = self.eval_expression(value, env);
                if self.is_error(&val) {
                    return val;
                }
                Object::ReturnValue(Box::new(val))
            }
            Stmt::Break => Object::Break,
            Stmt::Continue => Object::Continue,
            Stmt::If {
                condition,
                consequence,
                alternative,
            } => {
                let cond_val = self.eval_expression(condition, env);
                if self.is_error(&cond_val) {
                    return cond_val;
                }

                if cond_val.is_truthy() {
                    self.eval_block(consequence, env)
                } else if let Some(alt) = alternative {
                    self.eval_block(alt, env)
                } else {
                    Object::Null
                }
            }
            Stmt::While { condition, body } => {
                let mut result = Object::Null;

                loop {
                    let cond_val = self.eval_expression(condition, env);
                    if self.is_error(&cond_val) {
                        return cond_val;
                    }

                    if !cond_val.is_truthy() {
                        break;
                    }

                    result = self.eval_block(body, env);

                    match result {
                        Object::ReturnValue(_) | Object::Error(_) => return result,
                        Object::Break => {
                            result = Object::Null;
                            break;
                        }
                        Object::Continue => {
                            result = Object::Null;
                            continue;
                        }
                        _ => {}
                    }
                }

                result
            }
            Stmt::For {
                identifier,
                start_value,
                end_value,
                body,
            } => {
                let start_obj = self.eval_expression(start_value, env);
                if self.is_error(&start_obj) {
                    return start_obj;
                }

                let end_obj = self.eval_expression(end_value, env);
                if self.is_error(&end_obj) {
                    return end_obj;
                }

                let start = match start_obj {
                    Object::Integer(i) => i,
                    _ => {
                        return Object::Error(format!(
                            "For loop start value must be an integer, got '{}'",
                            start_obj.type_name()
                        ));
                    }
                };

                let end = match end_obj {
                    Object::Integer(i) => i,
                    _ => {
                        return Object::Error(format!(
                            "For loop end value must be an integer, got '{}'",
                            end_obj.type_name()
                        ));
                    }
                };

                let mut result = Object::Null;

                let for_env = Rc::new(RefCell::new(Environment::new_enclosed(Rc::clone(env))));
                let _ = for_env.borrow_mut().define(
                    identifier.clone(),
                    Object::Integer(start),
                    "int".to_string(),
                    false,
                );

                let range: Box<dyn Iterator<Item = i64>> = if start <= end {
                    Box::new(start..=end)
                } else {
                    Box::new((end..=start).rev())
                };

                for current in range {
                    let _ = for_env
                        .borrow_mut()
                        .set(identifier, Object::Integer(current));
                    result = self.eval_block(body, &for_env);

                    match result {
                        Object::ReturnValue(_) | Object::Error(_) => return result,
                        Object::Break => {
                            result = Object::Null;
                            break;
                        }
                        Object::Continue => {
                            result = Object::Null;
                            continue;
                        }
                        _ => {}
                    }
                }

                result
            }
            Stmt::Function {
                name,
                parameters,
                return_type,
                body,
            } => {
                let func = Object::Function {
                    parameters: parameters.clone(),
                    return_type: return_type.clone(),
                    body: body.clone(),
                    env: Rc::clone(env),
                };

                match env
                    .borrow_mut()
                    .define(name.clone(), func, "fun".to_string(), false)
                {
                    Ok(v) => v,
                    Err(e) => Object::Error(e),
                }
            }
            Stmt::Expression(expr) => self.eval_expression(expr, env),
        }
    }

    pub fn eval_block(&mut self, statements: &[Stmt], env: &Rc<RefCell<Environment>>) -> Object {
        let block_env = Rc::new(RefCell::new(Environment::new_enclosed(Rc::clone(env))));
        let mut result = Object::Null;

        for stmt in statements {
            result = self.eval_statement(stmt, &block_env);

            match result {
                Object::ReturnValue(_) | Object::Break | Object::Continue | Object::Error(_) => {
                    return result;
                }
                _ => {}
            }
        }

        result
    }

    pub fn eval_expression(&mut self, expr: &Expr, env: &Rc<RefCell<Environment>>) -> Object {
        match expr {
            Expr::IntLiteral(val) => Object::Integer(*val),
            Expr::FloatLiteral(val) => Object::Float(*val),
            Expr::StringLiteral(val) => Object::String(val.clone()),
            Expr::BooleanLiteral(val) => Object::Boolean(*val),
            Expr::NoneLiteral => Object::Null,
            Expr::Identifier(name) => match env.borrow().get(name) {
                Some(obj) => obj,
                None => Object::Error(format!("Identifier not found: '{}'", name)),
            },
            Expr::Prefix { operator, right } => {
                let right_obj = self.eval_expression(right, env);
                if self.is_error(&right_obj) {
                    return right_obj;
                }
                self.eval_prefix_expression(operator, &right_obj)
            }
            Expr::Infix {
                left,
                operator,
                right,
            } => {
                if self.is_assignment_operator(operator) {
                    return self.eval_assignment_expression(left, operator, right, env);
                }

                let left_obj = self.eval_expression(left, env);
                if self.is_error(&left_obj) {
                    return left_obj;
                }

                let right_obj = self.eval_expression(right, env);
                if self.is_error(&right_obj) {
                    return right_obj;
                }

                self.eval_infix_expression(operator, &left_obj, &right_obj)
            }
            Expr::Cast { left, cast_type } => {
                let val = self.eval_expression(left, env);
                if self.is_error(&val) {
                    return val;
                }
                self.eval_cast_expression(&val, cast_type)
            }
            Expr::Ternary {
                condition,
                consequence,
                alternative,
            } => {
                let cond_val = self.eval_expression(condition, env);
                if self.is_error(&cond_val) {
                    return cond_val;
                }

                if cond_val.is_truthy() {
                    self.eval_expression(consequence, env)
                } else {
                    self.eval_expression(alternative, env)
                }
            }
            Expr::Call {
                function,
                arguments,
            } => {
                let func_obj = self.eval_expression(function, env);
                if self.is_error(&func_obj) {
                    return func_obj;
                }

                let mut args = Vec::new();
                for arg_expr in arguments {
                    let arg_val = self.eval_expression(arg_expr, env);
                    if self.is_error(&arg_val) {
                        return arg_val;
                    }
                    args.push(arg_val);
                }

                self.apply_function(&func_obj, args)
            }
            Expr::Array(elements) => self.eval_array_literal(elements, env),
            Expr::Index { left, index } => self.eval_index_expression(left, index, env),
            Expr::Slice {
                left,
                start,
                end,
                step,
            } => self.eval_slice_expression(left, start, end, step.as_deref(), env),
            Expr::MethodCall {
                object,
                method,
                arguments,
            } => self.eval_method_call(object, method, arguments, env),
        }
    }

    fn is_assignment_operator(&self, op: &str) -> bool {
        matches!(op, "=" | "+=" | "-=" | "*=" | "/=" | "%=")
    }

    fn eval_assignment_expression(
        &mut self,
        left: &Expr,
        operator: &str,
        right: &Expr,
        env: &Rc<RefCell<Environment>>,
    ) -> Object {
        let name = match left {
            Expr::Identifier(id) => id,
            _ => return Object::Error("Invalid assignment target".to_string()),
        };

        let right_val = self.eval_expression(right, env);
        if self.is_error(&right_val) {
            return right_val;
        }

        let new_value = if operator == "=" {
            right_val
        } else {
            let current_val = match env.borrow().get(name) {
                Some(val) => val,
                None => {
                    return Object::Error(format!("Variable '{}' not found for assignment", name));
                }
            };

            let op_char = match operator {
                "+=" => "+",
                "-=" => "-",
                "*=" => "*",
                "/=" => "/",
                "%=" => "%",
                _ => {
                    return Object::Error(format!(
                        "Unsupported assignment operator '{}'",
                        operator
                    ));
                }
            };

            let computed = self.eval_infix_expression(op_char, &current_val, &right_val);
            if self.is_error(&computed) {
                return computed;
            }
            computed
        };

        match env.borrow_mut().set(name, new_value.clone()) {
            Ok(_) => new_value,
            Err(e) => Object::Error(e),
        }
    }

    fn eval_prefix_expression(&self, operator: &str, right: &Object) -> Object {
        match operator {
            "!" => Object::Boolean(!right.is_truthy()),
            "-" => match right {
                Object::Integer(i) => Object::Integer(-i),
                Object::Float(f) => Object::Float(-f),
                _ => Object::Error(format!("Unknown operator: -{}", right.type_name())),
            },
            _ => Object::Error(format!(
                "Unknown operator: {}{}",
                operator,
                right.type_name()
            )),
        }
    }

    fn eval_infix_expression(&self, operator: &str, left: &Object, right: &Object) -> Object {
        match (left, right) {
            (Object::Integer(l), Object::Integer(r)) => match operator {
                "+" => Object::Integer(l + r),
                "-" => Object::Integer(l - r),
                "*" => Object::Integer(l * r),
                "/" => {
                    if *r == 0 {
                        Object::Error("Division by zero".to_string())
                    } else {
                        Object::Integer(l / r)
                    }
                }
                "%" => {
                    if *r == 0 {
                        Object::Error("Modulo by zero".to_string())
                    } else {
                        Object::Integer(l % r)
                    }
                }
                "^" => Object::Integer(l.pow(*r as u32)),
                "==" => Object::Boolean(l == r),
                "!=" => Object::Boolean(l != r),
                "<" => Object::Boolean(l < r),
                "<=" => Object::Boolean(l <= r),
                ">" => Object::Boolean(l > r),
                ">=" => Object::Boolean(l >= r),
                _ => Object::Error(format!("Unknown operator: int {} int", operator)),
            },
            (Object::Float(l), Object::Float(r)) => match operator {
                "+" => Object::Float(l + r),
                "-" => Object::Float(l - r),
                "*" => Object::Float(l * r),
                "/" => Object::Float(l / r),
                "%" => Object::Float(l % r),
                "^" => Object::Float(l.powf(*r)),
                "==" => Object::Boolean(l == r),
                "!=" => Object::Boolean(l != r),
                "<" => Object::Boolean(l < r),
                "<=" => Object::Boolean(l <= r),
                ">" => Object::Boolean(l > r),
                ">=" => Object::Boolean(l >= r),
                _ => Object::Error(format!("Unknown operator: float {} float", operator)),
            },
            (Object::Integer(l), Object::Float(r)) => match operator {
                "+" => Object::Float(*l as f64 + r),
                "-" => Object::Float(*l as f64 - r),
                "*" => Object::Float(*l as f64 * r),
                "/" => Object::Float(*l as f64 / r),
                "==" => Object::Boolean(*l as f64 == *r),
                "!=" => Object::Boolean(*l as f64 != *r),
                "<" => Object::Boolean((*l as f64) < *r),
                ">" => Object::Boolean((*l as f64) > *r),
                _ => Object::Error(format!("Unknown operator: int {} float", operator)),
            },
            (Object::Float(l), Object::Integer(r)) => match operator {
                "+" => Object::Float(l + *r as f64),
                "-" => Object::Float(l - *r as f64),
                "*" => Object::Float(l * *r as f64),
                "/" => Object::Float(l / *r as f64),
                "==" => Object::Boolean(*l == *r as f64),
                "!=" => Object::Boolean(*l != *r as f64),
                "<" => Object::Boolean(*l < (*r as f64)),
                ">" => Object::Boolean(*l > (*r as f64)),
                _ => Object::Error(format!("Unknown operator: float {} int", operator)),
            },
            (Object::String(l), Object::String(r)) => match operator {
                "+" => Object::String(format!("{}{}", l, r)),
                "==" => Object::Boolean(l == r),
                "!=" => Object::Boolean(l != r),
                _ => Object::Error(format!("Unknown operator: str {} str", operator)),
            },
            (Object::String(l), other) => match operator {
                "+" => Object::String(format!("{}{}", l, other.inspect())),
                _ => Object::Error(format!(
                    "Unknown operator: str {} {}",
                    operator,
                    other.type_name()
                )),
            },
            (other, Object::String(r)) => match operator {
                "+" => Object::String(format!("{}{}", other.inspect(), r)),
                _ => Object::Error(format!(
                    "Unknown operator: {} {} str",
                    other.type_name(),
                    operator
                )),
            },
            (Object::Boolean(l), Object::Boolean(r)) => match operator {
                "==" => Object::Boolean(l == r),
                "!=" => Object::Boolean(l != r),
                "&&" => Object::Boolean(*l && *r),
                "||" => Object::Boolean(*l || *r),
                _ => Object::Error(format!("Unknown operator: bool {} bool", operator)),
            },
            (
                Object::Array {
                    element_type: lt,
                    elements: le,
                },
                Object::Array {
                    element_type: rt,
                    elements: re,
                },
            ) => match operator {
                "+" => {
                    if lt != rt {
                        return Object::Error(format!(
                            "Type mismatch: cannot concatenate array<{}> with array<{}>",
                            lt, rt
                        ));
                    }
                    let mut combined = le.borrow().clone();
                    combined.extend(re.borrow().iter().cloned());
                    Object::Array {
                        element_type: lt.clone(),
                        elements: Rc::new(RefCell::new(combined)),
                    }
                }
                "==" => Object::Boolean(lt == rt && *le.borrow() == *re.borrow()),
                "!=" => Object::Boolean(lt != rt || *le.borrow() != *re.borrow()),
                _ => Object::Error(format!("Unknown operator: array {} array", operator)),
            },
            _ => Object::Error(format!(
                "Type mismatch: {} {} {}",
                left.type_name(),
                operator,
                right.type_name()
            )),
        }
    }

    fn eval_cast_expression(&self, val: &Object, target_type: &str) -> Object {
        match target_type {
            "int" => match val {
                Object::Integer(i) => Object::Integer(*i),
                Object::Float(f) => Object::Integer(*f as i64),
                Object::String(s) => match s.parse::<i64>() {
                    Ok(i) => Object::Integer(i),
                    Err(_) => Object::Error(format!("Cannot cast string '{}' to int", s)),
                },
                Object::Boolean(b) => Object::Integer(if *b { 1 } else { 0 }),
                _ => Object::Error(format!("Cannot cast {} to int", val.type_name())),
            },
            "float" => match val {
                Object::Float(f) => Object::Float(*f),
                Object::Integer(i) => Object::Float(*i as f64),
                Object::String(s) => match s.parse::<f64>() {
                    Ok(f) => Object::Float(f),
                    Err(_) => Object::Error(format!("Cannot cast string '{}' to float", s)),
                },
                _ => Object::Error(format!("Cannot cast {} to float", val.type_name())),
            },
            "str" => Object::String(val.inspect()),
            "bool" => Object::Boolean(val.is_truthy()),
            _ => Object::Error(format!("Unknown type for casting: '{}'", target_type)),
        }
    }

    fn apply_function(&mut self, func: &Object, args: Vec<Object>) -> Object {
        match func {
            Object::BuiltinFunction(name) => {
                if name == "print" {
                    let output = args
                        .iter()
                        .map(|a| a.inspect())
                        .collect::<Vec<String>>()
                        .join(" ");
                    println!("{}", output);
                    self.stdout.push(output);
                    Object::Null
                } else {
                    Object::Error(format!("Unknown builtin function '{}'", name))
                }
            }
            Object::Function {
                parameters,
                body,
                env,
                ..
            } => {
                if parameters.len() != args.len() {
                    return Object::Error(format!(
                        "Argument count mismatch: expected {}, got {}",
                        parameters.len(),
                        args.len()
                    ));
                }

                let call_env = Rc::new(RefCell::new(Environment::new_enclosed(Rc::clone(env))));

                for (param, arg) in parameters.iter().zip(args) {
                    if param.var_type != "auto"
                        && arg.type_name() != "null"
                        && arg.type_name() != param.var_type
                    {
                        return Object::Error(format!(
                            "Type mismatch for parameter '{}': expected '{}', got '{}'",
                            param.name,
                            param.var_type,
                            arg.type_name()
                        ));
                    }
                    let _ = call_env.borrow_mut().define(
                        param.name.clone(),
                        arg,
                        param.var_type.clone(),
                        false,
                    );
                }

                let result = self.eval_block(body, &call_env);
                match result {
                    Object::ReturnValue(val) => *val,
                    _ => result,
                }
            }
            _ => Object::Error(format!("'{}' is not a callable function", func.type_name())),
        }
    }

    fn check_binding_type(
        &self,
        val: Object,
        var_type: &str,
        name: &str,
        kind: &str,
    ) -> Result<Object, String> {
        if var_type == "auto" || val.type_name() == "null" {
            return Ok(val);
        }

        if let Object::Array {
            element_type,
            elements,
        } = val
        {
            if element_type.is_empty() {
                return Ok(Object::Array {
                    element_type: var_type.to_string(),
                    elements,
                });
            }
            if element_type != var_type {
                return Err(format!(
                    "Type mismatch: cannot assign array<{}> to {} '{}' of type '{}'",
                    element_type, kind, name, var_type
                ));
            }
            return Ok(Object::Array {
                element_type,
                elements,
            });
        }

        if val.type_name() != var_type {
            return Err(format!(
                "Type mismatch: cannot assign value of type '{}' to {} '{}' of type '{}'",
                val.type_name(),
                kind,
                name,
                var_type
            ));
        }

        Ok(val)
    }

    fn eval_array_literal(
        &mut self,
        exprs: &[Expr],
        env: &Rc<RefCell<Environment>>,
    ) -> Object {
        let mut elements = Vec::with_capacity(exprs.len());
        let mut element_type = String::new();

        for expr in exprs {
            let val = self.eval_expression(expr, env);
            if self.is_error(&val) {
                return val;
            }
            let val_type = val.type_name().to_string();
            if element_type.is_empty() {
                element_type = val_type;
            } else if val_type != element_type {
                return Object::Error(format!(
                    "Type mismatch in array: expected '{}' but got '{}'",
                    element_type, val_type
                ));
            }
            elements.push(val);
        }

        Object::Array {
            element_type,
            elements: Rc::new(RefCell::new(elements)),
        }
    }

    fn eval_index_expression(
        &mut self,
        left: &Expr,
        index: &Expr,
        env: &Rc<RefCell<Environment>>,
    ) -> Object {
        let left_obj = self.eval_expression(left, env);
        if self.is_error(&left_obj) {
            return left_obj;
        }
        let idx_obj = self.eval_expression(index, env);
        if self.is_error(&idx_obj) {
            return idx_obj;
        }

        match (left_obj, idx_obj) {
            (Object::Array { elements, .. }, Object::Integer(i)) => {
                let list = elements.borrow();
                if i < 0 || (i as usize) >= list.len() {
                    return Object::Error(format!(
                        "Index out of bounds: index {} for array of length {}",
                        i,
                        list.len()
                    ));
                }
                list[i as usize].clone()
            }
            (l, r) => Object::Error(format!(
                "Index operator not supported: {}[{}]",
                l.type_name(),
                r.type_name()
            )),
        }
    }

    fn eval_slice_expression(
        &mut self,
        left: &Expr,
        start: &Expr,
        end: &Expr,
        step: Option<&Expr>,
        env: &Rc<RefCell<Environment>>,
    ) -> Object {
        let left_obj = self.eval_expression(left, env);
        if self.is_error(&left_obj) {
            return left_obj;
        }
        let start_obj = self.eval_expression(start, env);
        if self.is_error(&start_obj) {
            return start_obj;
        }
        let end_obj = self.eval_expression(end, env);
        if self.is_error(&end_obj) {
            return end_obj;
        }

        let step_val = match step {
            Some(step_expr) => {
                let s = self.eval_expression(step_expr, env);
                if self.is_error(&s) {
                    return s;
                }
                match s {
                    Object::Integer(v) if v > 0 => v as usize,
                    Object::Integer(v) => {
                        return Object::Error(format!("Slice step must be positive, got {}", v));
                    }
                    other => {
                        return Object::Error(format!(
                            "Slice step must be int, got '{}'",
                            other.type_name()
                        ));
                    }
                }
            }
            None => 1,
        };

        match (left_obj, start_obj, end_obj) {
            (
                Object::Array {
                    element_type,
                    elements,
                },
                Object::Integer(s),
                Object::Integer(e),
            ) => {
                let list = elements.borrow();
                if s < 0 || e < s || (e as usize) >= list.len() {
                    return Object::Error(format!(
                        "Slice out of bounds: {}:{} for array of length {}",
                        s,
                        e,
                        list.len()
                    ));
                }
                let sliced: Vec<Object> = (s as usize..=e as usize)
                    .step_by(step_val)
                    .map(|idx| list[idx].clone())
                    .collect();
                Object::Array {
                    element_type,
                    elements: Rc::new(RefCell::new(sliced)),
                }
            }
            (l, s, e) => Object::Error(format!(
                "Slice operator not supported: {}[{}:{}]",
                l.type_name(),
                s.type_name(),
                e.type_name()
            )),
        }
    }

    fn eval_method_call(
        &mut self,
        object: &Expr,
        method: &str,
        arguments: &[Expr],
        env: &Rc<RefCell<Environment>>,
    ) -> Object {
        let obj = self.eval_expression(object, env);
        if self.is_error(&obj) {
            return obj;
        }

        let mut args = Vec::with_capacity(arguments.len());
        for arg in arguments {
            let val = self.eval_expression(arg, env);
            if self.is_error(&val) {
                return val;
            }
            args.push(val);
        }

        match obj {
            Object::Array {
                element_type,
                elements,
            } => self.eval_array_method(&element_type, &elements, method, args),
            other => Object::Error(format!(
                "Type '{}' does not support method '.{}()'",
                other.type_name(),
                method
            )),
        }
    }

    fn eval_array_method(
        &self,
        element_type: &str,
        elements: &Rc<RefCell<Vec<Object>>>,
        method: &str,
        args: Vec<Object>,
    ) -> Object {
        match method {
            "add" => match args.as_slice() {
                [value] => {
                    if !element_type.is_empty() && value.type_name() != element_type {
                        return Object::Error(format!(
                            "Type mismatch: cannot add '{}' to array<{}>",
                            value.type_name(),
                            element_type
                        ));
                    }
                    elements.borrow_mut().push(value.clone());
                    Object::Null
                }
                [Object::Integer(idx), value] => {
                    if !element_type.is_empty() && value.type_name() != element_type {
                        return Object::Error(format!(
                            "Type mismatch: cannot add '{}' to array<{}>",
                            value.type_name(),
                            element_type
                        ));
                    }
                    let mut list = elements.borrow_mut();
                    if *idx < 0 || (*idx as usize) > list.len() {
                        return Object::Error(format!(
                            "Index out of bounds: cannot insert at {} for array of length {}",
                            idx,
                            list.len()
                        ));
                    }
                    list.insert(*idx as usize, value.clone());
                    Object::Null
                }
                _ => Object::Error(
                    "Invalid arguments for add(): expected add(value) or add(index, value)"
                        .to_string(),
                ),
            },
            "delete" => match args.as_slice() {
                [value] => {
                    if !element_type.is_empty() && value.type_name() != element_type {
                        return Object::Error(format!(
                            "Type mismatch: cannot delete '{}' from array<{}>",
                            value.type_name(),
                            element_type
                        ));
                    }
                    let mut list = elements.borrow_mut();
                    if let Some(pos) = list.iter().position(|item| item == value) {
                        list.remove(pos);
                        Object::Null
                    } else {
                        Object::Error(format!("Value '{}' not found in array", value.inspect()))
                    }
                }
                [Object::Integer(idx), value] => {
                    if !element_type.is_empty() && value.type_name() != element_type {
                        return Object::Error(format!(
                            "Type mismatch: cannot delete '{}' from array<{}>",
                            value.type_name(),
                            element_type
                        ));
                    }
                    let mut list = elements.borrow_mut();
                    if *idx < 0 || (*idx as usize) >= list.len() {
                        return Object::Error(format!(
                            "Index out of bounds: index {} for array of length {}",
                            idx,
                            list.len()
                        ));
                    }
                    if list[*idx as usize] != *value {
                        return Object::Error(format!(
                            "Value mismatch at index {}: expected '{}', found '{}'",
                            idx,
                            value.inspect(),
                            list[*idx as usize].inspect()
                        ));
                    }
                    list.remove(*idx as usize);
                    Object::Null
                }
                _ => Object::Error(
                    "Invalid arguments for delete(): expected delete(value) or delete(index, value)"
                        .to_string(),
                ),
            },
            "reverse" => {
                if !args.is_empty() {
                    return Object::Error("reverse() takes no arguments".to_string());
                }
                elements.borrow_mut().reverse();
                Object::Null
            }
            "sort" => {
                if !args.is_empty() {
                    return Object::Error("sort() takes no arguments".to_string());
                }
                elements.borrow_mut().sort_by(|a, b| match (a, b) {
                    (Object::Integer(x), Object::Integer(y)) => x.cmp(y),
                    (Object::Float(x), Object::Float(y)) => {
                        x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal)
                    }
                    (Object::String(x), Object::String(y)) => x.cmp(y),
                    (Object::Boolean(x), Object::Boolean(y)) => x.cmp(y),
                    _ => std::cmp::Ordering::Equal,
                });
                Object::Null
            }
            _ => Object::Error(format!("Unknown array method: '.{}()'", method)),
        }
    }

    fn is_error(&self, obj: &Object) -> bool {
        matches!(obj, Object::Error(_))
    }
}

#[cfg(test)]
#[path = "../tests/unit/array_test.rs"]
mod array_tests;

#[cfg(test)]
mod tests {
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
}
