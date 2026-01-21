#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Symbol {
    NonTerminal(String),
    Terminal(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Rule {
    pub lhs: Symbol,
    pub rhs: Vec<Symbol>,
}

pub fn get_rule() -> Vec<Rule> {
    let mut rules = vec![
        // Level 1: Start
        Rule {
            lhs: Symbol::NonTerminal("start".into()),
            rhs: vec![Symbol::NonTerminal("sum".into())],
        },
        // Level 2: Sum - Subtract
        Rule {
            lhs: Symbol::NonTerminal("sum".into()),
            rhs: vec![
                Symbol::NonTerminal("sum".into()),
                Symbol::Terminal("+".into()),
                Symbol::NonTerminal("mul".into()),
            ],
        },
        Rule {
            lhs: Symbol::NonTerminal("sum".into()),
            rhs: vec![
                Symbol::NonTerminal("sum".into()),
                Symbol::Terminal("-".into()),
                Symbol::NonTerminal("mul".into()),
            ],
        },
        Rule {
            lhs: Symbol::NonTerminal("sum".into()),
            rhs: vec![Symbol::NonTerminal("mul".into())],
        },
        // Level 3: Mul - Division
        Rule {
            lhs: Symbol::NonTerminal("mul".into()),
            rhs: vec![
                Symbol::NonTerminal("mul".into()),
                Symbol::Terminal("*".into()),
                Symbol::NonTerminal("pow".into()),
            ],
        },
        Rule {
            lhs: Symbol::NonTerminal("mul".into()),
            rhs: vec![
                Symbol::NonTerminal("mul".into()),
                Symbol::Terminal("/".into()),
                Symbol::NonTerminal("pow".into()),
            ],
        },
        Rule {
            lhs: Symbol::NonTerminal("mul".into()),
            rhs: vec![Symbol::NonTerminal("pow".into())],
        },
        // Level 3.5:
        // // Rule: pow -> term ^ pow
        // Note the Right Recursion here (pow is on the right)
        Rule {
            lhs: Symbol::NonTerminal("pow".into()),
            rhs: vec![
                Symbol::NonTerminal("term".into()),
                Symbol::Terminal("^".into()),
                Symbol::NonTerminal("pow".into()),
            ],
        },
        // Rule: pow -> term (Fall through)
        Rule {
            lhs: Symbol::NonTerminal("pow".into()),
            rhs: vec![Symbol::NonTerminal("term".into())],
        },
        // Level 4: Term
        // A term is either a Parenthesis Group OR a Number
        Rule {
            lhs: Symbol::NonTerminal("term".into()),
            rhs: vec![
                Symbol::Terminal("(".into()),
                Symbol::NonTerminal("sum".into()),
                Symbol::Terminal(")".into()),
            ],
        },
        Rule {
            lhs: Symbol::NonTerminal("term".into()),
            rhs: vec![Symbol::NonTerminal("number".into())],
        },
        // Level 5: Number (The Recursion)
        // Rule: number -> number digit (Left Recursion)
        Rule {
            lhs: Symbol::NonTerminal("number".into()),
            rhs: vec![
                Symbol::NonTerminal("number".into()),
                Symbol::NonTerminal("digit".into()),
            ],
        },
        // Rule: number -> digit
        Rule {
            lhs: Symbol::NonTerminal("number".into()),
            rhs: vec![Symbol::NonTerminal("digit".into())],
        },
    ];
    // Level 6: Digits 0-9 (Generated automatically)
    for i in 0..=9 {
        rules.push(Rule {
            lhs: Symbol::NonTerminal("digit".into()),
            rhs: vec![Symbol::Terminal(i.to_string())],
        });
    }

    rules
}
