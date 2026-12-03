use std::collections::{HashMap, HashSet};

use crate::aoc::Part;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Tree {
    x: usize,
    y: usize,
}

impl Tree {
    fn distance_to(self, other: Tree) -> (isize, isize) {
        (
            other.x as isize - self.x as isize,
            other.y as isize - self.y as isize,
        )
    }
}

#[derive(Debug)]
struct TreeIndex {
    by_xy: HashMap<(usize, usize), Tree>,
    by_x: HashMap<usize, Vec<Tree>>,
    by_y: HashMap<usize, Vec<Tree>>,
}

pub fn day_3(input: &str, part: Part) -> Result<String, String> {    
    let trees = parse_trees(input).collect::<Vec<_>>();
    let tree_index = index_trees(&trees);

    match part {
        Part::PartOne => {
            // Check squares by treating each tree as a top-left candidate
            let mut tree_squares = vec![];
            for top_left_candidate in &trees {
                for top_right_candidate in tree_index.by_y.get(&top_left_candidate.y).unwrap_or(&vec![]) {
                    if top_right_candidate.x <= top_left_candidate.x {
                        continue;
                    }
        
                    let width = top_right_candidate.x - top_left_candidate.x;
        
                    for bottom_left_candidate in tree_index.by_x.get(&top_left_candidate.x).unwrap_or(&vec![]) {
                        if bottom_left_candidate.y <= top_left_candidate.y {
                            continue;
                        }
        
                        let height = bottom_left_candidate.y - top_left_candidate.y;
        
                        if width != height {
                            // Not a square
                            continue;
                        }
        
                        let bottom_right_candidate = tree_index.by_xy.get(&(top_right_candidate.x, bottom_left_candidate.y));
                        if let Some(bottom_right_candidate) = bottom_right_candidate {
                            tree_squares.push((
                                *top_left_candidate,
                                *top_right_candidate,
                                *bottom_left_candidate,
                                *bottom_right_candidate,
                            ))
                        }
                    }
                }
            }

            Ok(tree_squares.len().to_string())
        }

        Part::PartTwo => {
            let mut tree_squares = HashSet::new();
            for t1 in &trees {
                for t2 in &trees {
                    if t1 == t2 {
                        continue;
                    }
                    
                    let (xd, yd) = t1.distance_to(*t2);
                    if xd < 0 && yd < 0 {
                        continue;
                    }

                    let (Ok(x_t3), Ok(y_t3)) = ((t2.x as isize + yd).try_into(), (t2.y as isize - xd).try_into()) else {
                        continue;
                    };

                    let Some(t3) = tree_index.by_xy.get(&(x_t3, y_t3)) else {
                        continue;
                    };

                    let (Ok(x_t4), Ok(y_t4)) = ((t1.x as isize + yd).try_into(), (t1.y as isize - xd).try_into()) else {
                        continue;
                    };
                    let Some(t4) = tree_index.by_xy.get(&(x_t4, y_t4)) else {
                        continue;
                    };

                    let mut trees = [*t1, *t2, *t3, *t4];
                    trees.sort();
                    tree_squares.insert(trees);
                }
            }

            Ok(tree_squares.len().to_string())
        }
    }
}

fn parse_trees(input: &str) -> impl Iterator<Item = Tree> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)|
            line
                .chars()
                .enumerate()
                .filter_map(move |(x, c)|
                    match c {
                        '#' => Some(Tree { x, y }),
                        _ => None,
                    }
                )
        )
}

fn index_trees<'t>(trees: &[Tree]) -> TreeIndex {
    let mut index = TreeIndex {
        by_xy: HashMap::new(),
        by_x: HashMap::new(),
        by_y: HashMap::new(),
    };

    for tree in trees {
        index.by_xy.insert((tree.x, tree.y), *tree);
        index.by_x.entry(tree.x).or_default().push(*tree);
        index.by_y.entry(tree.y).or_default().push(*tree);
    }

    index
}
