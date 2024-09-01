use iced_x86::code_asm::CodeAssembler;
use lexer::token::LiteralConstantType;
use parser::{abstract_syntax_tree::BinaryOperator, expression::Expression};

pub fn eval_int(a: &CodeAssembler, expression: Expression) -> i32 {
    match expression {
        Expression::LiteralExpression(litteral) => match litteral {
            LiteralConstantType::Integer(int) => int.parse::<i32>().unwrap(),
            _ => 0,
        },
        Expression::IdentifiedExpression { identifier } => {
            return 0;
        }
        Expression::BinaryExpression {
            left,
            operator,
            right,
        } => match operator.unwrap() {
            BinaryOperator::Add => eval_int(&a, left.unwrap()) + eval_int(&a, right.unwrap()),
            BinaryOperator::Subtract => eval_int(&a, left.unwrap()) - eval_int(&a, right.unwrap()),
            BinaryOperator::Asterisk => eval_int(&a, left.unwrap()) * eval_int(&a, right.unwrap()),
            BinaryOperator::Slash => eval_int(&a, left.unwrap()) / eval_int(&a, right.unwrap()),
            _ => 0,
        },

        _ => 0,
    }
}

pub fn eval_float(expression: Expression) -> f32 {
    0.0
}

pub fn eval_bool(expression: Expression) -> bool {
    false
}
