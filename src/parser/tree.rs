use crate::rules::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum ParseTree {
    Terminal(String),
    NonTerminal {
        name: String,
        children: Vec<ParseTree>,
    },
}

pub fn extract_tree(
    chart: &Vec<HashMap<(Rule, usize, usize), Vec<(Symbol, usize, usize)>>>,
    grammar: &Vec<Rule>,
    input: &[String],
) -> Option<ParseTree> {
    // 1. Find the Root Item
    // We look in the LAST set (chart.len() - 1)
    let end_pos = chart.len() - 1;
    let start_symbol = &grammar[0].lhs; // Assuming rule 0 is the start
    let mut visited = HashSet::new();
    // Search for a completed Start Rule that spans the whole input (start=0)
    for ((rule, dot, start), _) in &chart[end_pos] {
        if *start == 0 && *dot == rule.rhs.len() && &rule.lhs == start_symbol {
            // FOUND IT! Start recursion.
            let children = build_recursion(
                chart,
                grammar,
                input,
                (rule.clone(), *dot, *start),
                end_pos,
                &mut visited,
            );

            return Some(ParseTree::NonTerminal {
                name: match &rule.lhs {
                    Symbol::NonTerminal(n) => n.clone(),
                    _ => "Root".into(),
                },
                children,
            });
        }
    }
    None // Parse Failed
}
use std::collections::HashSet;

// 1. Define a Key to track what we are visiting
// We need (RuleIndex, Dot, StartPos, EndPos) to uniquely identify a node in the recursive stack
type VisitedKey = (usize, usize, usize, usize);

fn build_recursion(
    chart: &Vec<HashMap<(Rule, usize, usize), Vec<(Symbol, usize, usize)>>>,
    grammar: &Vec<Rule>,
    input: &[String],
    current_item: (Rule, usize, usize),
    end_pos: usize,
    visited: &mut HashSet<VisitedKey>, // <--- NEW ARGUMENT
) -> Vec<ParseTree> {
    let (rule, dot, start) = current_item;

    // BASE CASE 1: Start of rule
    if dot == 0 {
        return Vec::new();
    }

    // BASE CASE 2: Cycle Detection
    // We need to map the Rule object back to an index or hash it directly.
    // For simplicity, let's assume Rule is hashable or we find its index.
    // Ideally, pass 'rule_index' instead of 'Rule' object to this function for performance.
    // Here is a workaround using the rule directly if it implements Hash:

    // NOTE: This check prevents A -> B -> A loops
    // If you are using Rule objects, you might need to find the index:
    let rule_idx = grammar.iter().position(|r| r == &rule).unwrap_or(0);
    let key = (rule_idx, dot, start, end_pos);

    if !visited.insert(key) {
        // We have been here before in this stack! CYCLE DETECTED.
        return vec![ParseTree::Terminal(format!("<CYCLE: {:?}>", rule.lhs))];
    }

    // --- Standard Logic ---
    let links = chart[end_pos]
        .get(&(rule.clone(), dot, start))
        .expect("Tree Broken");
    let (symbol, child_start, child_end) = &links[0];

    // Recurse Left (Prefix)
    let prefix_item = (rule.clone(), dot - 1, start);
    // Pass 'visited' down
    let mut siblings = build_recursion(chart, grammar, input, prefix_item, *child_start, visited);

    // Recurse Right (Child)
    match symbol {
        Symbol::Terminal(_) => {
            let token_str = input[*child_start].clone();
            siblings.push(ParseTree::Terminal(token_str));
        }
        Symbol::NonTerminal(nt_name) => {
            for ((c_rule, c_dot, c_start), _) in &chart[*child_end] {
                if *c_start == *child_start && *c_dot == c_rule.rhs.len() && &c_rule.lhs == symbol {
                    // Recurse into child
                    // Pass 'visited' down
                    let grand_children = build_recursion(
                        chart,
                        grammar,
                        input,
                        (c_rule.clone(), *c_dot, *c_start),
                        *child_end,
                        visited,
                    );

                    siblings.push(ParseTree::NonTerminal {
                        name: nt_name.clone(),
                        children: grand_children,
                    });
                    break;
                }
            }
        }
    }

    // CLEANUP: Remove self from visited set before returning (Backtracking)
    // This allows this node to be visited again by *other* branches, just not its own children.
    visited.remove(&key);

    siblings
}

/// Recursive helper function
/// - node: The current node to draw
/// - prefix: The string of bars/spaces accumulated from parents
/// - is_last: Is this node the last child in its parent's list?
fn print_tree_recursive(node: &ParseTree, prefix: &str, is_last: bool) {
    // 1. Determine the connector for the current node
    let connector = if is_last {
        "└── " // Corner connector for the last item
    } else {
        "├── " // T-connector for items in the middle
    };

    // 2. Print the current node's name
    match node {
        ParseTree::Terminal(value) => {
            // Print terminals in quotes to distinguish them
            println!("{}{}{:?}", prefix, connector, value);
        }
        ParseTree::NonTerminal { name, children } => {
            println!("{}{}{}", prefix, connector, name);

            // 3. Prepare prefix for children
            // If we are the last child, our children don't need a vertical bar below us.
            // If we are NOT the last child, there are siblings below us, so draw a vertical bar.
            let child_prefix = if is_last {
                "    " // 4 spaces
            } else {
                "│   " // Bar + 3 spaces
            };
            let new_prefix = format!("{}{}", prefix, child_prefix);

            // 4. Recurse
            for (i, child) in children.iter().enumerate() {
                // Check if this specific child is the last one in the list
                let is_last_child = i == children.len() - 1;
                print_tree_recursive(child, &new_prefix, is_last_child);
            }
        }
    }
}

pub fn print_tree(tree: &ParseTree) {
    // Start with an empty prefix and treat root as the "last child"
    print_tree_recursive(tree, "", true);
}
