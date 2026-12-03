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

impl TreeIndex {
    fn navigate<'t>(&'t self, from: Tree, by_x: isize, by_y: isize) -> Option<&'t Tree> {
        let Ok(from_x): Result<isize, _> = from.x.try_into() else { return None };
        let Ok(from_y): Result<isize, _> = from.y.try_into() else { return None };

        let Ok(x) = (from_x + by_x).try_into() else { return None };
        let Ok(y) = (from_y + by_y).try_into() else { return None };
        
        self.by_xy.get(&(x, y))
    }
}

pub fn day_3(input: &str, part: Part) -> Result<String, String> {    
    let trees = parse_trees(input).collect::<Vec<_>>();
    let tree_index = index_trees(&trees);

    let mut tree_squares = HashSet::new();
    for t1 in &trees {
        for t2 in &trees {
            if t1 == t2 {
                continue;
            }
            
            let (xd, yd) = t1.distance_to(*t2);

            // Non-rotated squares only for part 1
            if part == Part::PartOne && !(xd == 0 || yd == 0) {
                continue;
            }

            let Some(t3) = tree_index.navigate(*t2, yd, -xd) else {
                continue;
            };
            let Some(t4) = tree_index.navigate(*t1, yd, -xd) else {
                continue;
            };

            let mut trees = [*t1, *t2, *t3, *t4];
            trees.sort();
            tree_squares.insert(trees);
        }
    }

    Ok(tree_squares.len().to_string())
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
