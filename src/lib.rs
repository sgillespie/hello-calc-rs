use chumsky::prelude::*;

#[derive(Debug)]
pub enum Expr {
    Lit(i32),
    Neg(Box<Expr>),
    Mult(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
}

pub fn run_calc(input: &str) -> Result<i32, Vec<String>> {
    match parser().parse(input).into_result() {
        Ok(out) => match eval(&out) {
            Ok(res) => Ok(res),
            Err(err) => Err(vec![err]),
        },
        Err(parse_errs) => {
            let err_strs = parse_errs.iter().map(|err| format!("{:?}", err)).collect();
            Err(err_strs)
        }
    }
}

pub fn parser<'src>() -> impl Parser<'src, &'src str, Expr> {
    recursive(|expr| {
        let int = text::int(10)
            .map(|s: &str| Expr::Lit(s.parse().unwrap()))
            .padded();

        let atom = int.or(expr.delimited_by(just('('), just(')'))).padded();

        let op = |c| just(c).padded();

        let unary = op('-')
            .repeated()
            .at_most(1)
            .foldr(atom, |_, rhs| Expr::Neg(Box::new(rhs)));

        let product = unary.clone().foldl(
            choice((
                op('*').to(Expr::Mult as fn(_, _) -> _),
                op('/').to(Expr::Div as fn(_, _) -> _),
            ))
            .then(unary)
            .repeated(),
            |lhs, (op, rhs)| op(Box::new(lhs), Box::new(rhs)),
        );

        let sum = product.clone().foldl(
            choice((
                op('+').to(Expr::Add as fn(_, _) -> _),
                op('-').to(Expr::Sub as fn(_, _) -> _),
            ))
            .then(product)
            .repeated(),
            |lhs, (op, rhs)| op(Box::new(lhs), Box::new(rhs)),
        );

        sum
    })
}

pub fn eval(expr: &Expr) -> Result<i32, String> {
    match expr {
        Expr::Lit(num) => Ok(*num),
        Expr::Neg(expr) => Ok(-eval(expr)?),
        Expr::Mult(lhs, rhs) => Ok(eval(lhs)? * eval(rhs)?),
        Expr::Div(lhs, rhs) => Ok(eval(lhs)? / eval(rhs)?),
        Expr::Add(lhs, rhs) => Ok(eval(lhs)? + eval(rhs)?),
        Expr::Sub(lhs, rhs) => Ok(eval(lhs)? - eval(rhs)?),
    }
}
