use crate::rules::*;
use std::collections::{HashMap, VecDeque};

// The return type is
// (rule, dot, start_position)
pub fn earley_parse(
    input: &[String],
    grammar: &Vec<Rule>,
) -> Vec<HashMap<(Rule, usize, usize), Vec<(Symbol, usize, usize)>>> {
    let mut res = vec![HashMap::new(); input.len() + 1];
    res[0].insert((grammar[0].clone(), 0, 0), vec![]);
    for k in 0..=input.len() {
        let mut queue = res[k].keys().cloned().collect::<VecDeque<_>>();
        while let Some((rule, dot_idx, start_pos)) = queue.pop_front() {
            if dot_idx < rule.rhs.len() {
                match &rule.rhs[dot_idx] {
                    Symbol::NonTerminal(nt_name) => {
                        for r in grammar.iter() {
                            if let Symbol::NonTerminal(ref lhs) = r.lhs {
                                if lhs == nt_name {
                                    let new_item = (r.clone(), 0, k);
                                    if !res[k].contains_key(&new_item) {
                                        res[k].insert(new_item.clone(), Vec::new());
                                        queue.push_back(new_item);
                                    }
                                }
                            } else {
                                continue;
                            };
                        }
                    }
                    Symbol::Terminal(token) => {
                        if k < input.len() && token == &input[k] {
                            let new_item = (rule.clone(), dot_idx + 1, start_pos);

                            // 1. Create the Link: "We matched this Terminal from k to k+1"
                            // We matched the symbol currently at the dot (the terminal), not the LHS.
                            let link = (rule.rhs[dot_idx].clone(), k, k + 1);

                            // 2. Insert into NEXT set (k+1)
                            let entry = res[k + 1].entry(new_item.clone()).or_insert(Vec::new());

                            // 3. Add link. If item was new (empty links), queue it.
                            if entry.is_empty() {
                                // Note: In scanner, we don't strictly need to queue
                                // because the loop for k+1 hasn't started yet.
                            }
                            entry.push(link);
                        }
                    }
                }
            } else {
                // --- COMPLETER ---
                // The 'rule' is finished. It spans from 'start_pos' to 'k'.
                let finished_nt = &rule.lhs;

                // We need a snapshot of parents to avoid borrow errors
                let parent_items: Vec<_> = res[start_pos].keys().cloned().collect();

                for (p_rule, p_dot, p_start) in parent_items {
                    if p_dot < p_rule.rhs.len() {
                        if let Symbol::NonTerminal(expected_nt) = &p_rule.rhs[p_dot] {
                            if expected_nt
                                == match finished_nt {
                                    Symbol::NonTerminal(n) => n,
                                    _ => "",
                                }
                            {
                                // We advance the PARENT'S dot
                                let new_item = (p_rule.clone(), p_dot + 1, p_start);

                                // 1. Create the Link: "We matched a NonTerminal from start_pos to k"
                                let link = (finished_nt.clone(), start_pos, k);

                                // 2. Insert into CURRENT set (k)
                                let entry = res[k].entry(new_item.clone()).or_insert(Vec::new());

                                // 3. Logic: If this item is NEW, we must process it (Predict/Scan from the new dot).
                                if entry.is_empty() {
                                    queue.push_back(new_item);
                                }

                                // 4. Always add the link (for ambiguity/tree building)
                                if !entry.contains(&link) {
                                    entry.push(link);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    res
}
