use priority_queue::PriorityQueue;
use std::cmp;
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::board::Board;
use crate::book::Book;
use crate::eval::Eval;
use crate::movegen::MoveGen;
use crate::moves::Move;
use crate::side::Side;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchResult {
    pub node_count: u64,
    pub time: Duration,
    pub nps: f32,
    pub best_move: Option<Move>,
    pub eval: i32,
    pub pv: Vec<Move>,
}

impl SearchResult {
    pub fn new(
        node_count: u64,
        time: Duration,
        nps: f32,
        best_move: Option<Move>,
        eval: i32,
        pv: &[Move],
    ) -> Self {
        Self {
            node_count,
            time,
            nps,
            best_move,
            eval,
            pv: pv.to_vec(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchLimits {
    depth: u32,
}

impl SearchLimits {
    pub fn new(depth: u32) -> Self {
        Self { depth }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchConfig {
    depth: Option<u32>,
}

impl SearchConfig {
    pub fn new(depth: Option<u32>) -> Self {
        Self { depth }
    }

    pub fn resolve(&self) -> SearchLimits {
        SearchLimits::new(self.depth.unwrap_or(3))
    }
}

#[allow(unused)]
#[derive(Clone, Debug, Default)]
pub struct Search {
    eval: Eval,
    movegen: MoveGen,
    transposition_table: HashMap<u64, f32>,
    search_queue: PriorityQueue<Board, u32>,
    opening_book: Option<Book>,
    search_result: SearchResult,
}

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
struct Node {
    board: Board,
    moves: Vec<Move>,
    depth: u32,
    parent: Option<Box<Node>>,
    evaluation: Option<i32>,
}

impl Node {
    fn new(board: Board, moves: &[Move], depth: u32, parent: Option<Node>) -> Node {
        Node {
            board,
            moves: moves.to_vec(),
            depth,
            parent: parent.map(Box::new),
            evaluation: None,
        }
    }
}

impl Search {
    pub fn new() -> Self {
        Self {
            eval: Eval::new(),
            movegen: MoveGen::new(),
            transposition_table: HashMap::default(),
            search_queue: PriorityQueue::new(),
            opening_book: None,
            search_result: SearchResult::default(),
        }
    }

    pub fn set_opening_book(&mut self, book: Book) {
        self.opening_book = Some(book);
    }

    fn min_max(
        &mut self,
        node: &Node,
        max_depth: u32,
        side: &Side,
        max_min: bool,
    ) -> Option<(Node, i32)> {
        let mut max: i32 = -10000000;
        let mut best_node: Option<Node> = None;
        for mov in self
            .movegen
            .generate_moves(&node.board)
            .iter()
            .flat_map(|moveset| moveset.into_iter())
        {
            self.search_result.node_count += 1;
            let board_result: Board = node.board.apply(&mov).unwrap();
            let mut moves = node.moves.clone();
            moves.push(mov.clone());
            let new_node = Node::new(
                board_result.clone(),
                &moves,
                node.depth + 1,
                Some(node.clone()),
            );

            let (mut new_new_node, board_evaluation) = if node.depth + 1 == max_depth {
                (
                    new_node,
                    self.eval.eval(&board_result, side) * if max_min { 1 } else { -1 },
                )
            } else {
                let m = self.min_max(&new_node, max_depth, side, !max_min);
                if m.is_none() {
                    continue;
                }
                m.unwrap()
            };

            new_new_node.evaluation = Some(board_evaluation);

            max = cmp::max(new_new_node.evaluation?, max);
            if max == new_new_node.evaluation? {
                best_node = Some(new_new_node);
            }
        }

        Some((best_node?, max))
    }

    fn alpha_beta_max(
        &mut self,
        node: &Node,
        max_depth: u32,
        side: &Side,
        lower: i32,
        upper: i32,
    ) -> Option<(Node, i32)> {
        self.search_result.node_count += 1;
        let mut best_node: Option<Node> = None;
        let mut best_value = i32::MIN;

        let mut lower = lower;

        if node.depth == max_depth {
            return Some((
                node.clone(),
                self.eval.eval(&node.board, &node.board.get_turn()),
            ));
        }

        for mov in self
            .movegen
            .generate_moves(&node.board)
            .iter()
            .flat_map(|moveset| moveset.into_iter())
        {
            //dbg!(&mov);
            let mut moves = node.moves.clone();
            moves.push(mov.clone());
            let node = Node::new(
                node.board.apply(&mov).unwrap(),
                &moves,
                node.depth + 1,
                Some(node.clone()),
            );

            if let Some(result) = self.alpha_beta_min(&node, max_depth, side, lower, upper) {
                if result.1 > best_value {
                    best_value = result.1;
                    best_node = Some(result.0.clone());
                    if result.1 > lower {
                        lower = result.1;
                    }
                }
                if result.1 >= upper {
                    return Some(result);
                }
            } else {
                continue;
            }
        }

        best_node.map(|node| (node, best_value))
    }

    fn alpha_beta_min(
        &mut self,
        node: &Node,
        max_depth: u32,
        side: &Side,
        lower: i32,
        upper: i32,
    ) -> Option<(Node, i32)> {
        self.search_result.node_count += 1;
        let mut best_node: Option<Node> = None;
        let mut best_value = i32::MAX;

        let mut upper = upper;

        if node.depth == max_depth {
            return Some((
                node.clone(),
                -self.eval.eval(&node.board, &node.board.get_turn()),
            ));
        }

        for mov in self
            .movegen
            .generate_moves(&node.board)
            .iter()
            .flat_map(|moveset| moveset.into_iter())
        {
            //dbg!(&mov);
            let mut moves = node.moves.clone();
            moves.push(mov.clone());
            let node = Node::new(
                node.board.apply(&mov).unwrap(),
                &moves,
                node.depth + 1,
                Some(node.clone()),
            );

            if let Some(result) = self.alpha_beta_max(&node, max_depth, side, lower, upper) {
                if result.1 < best_value {
                    best_value = result.1;
                    best_node = Some(result.0.clone());
                    if result.1 < upper {
                        upper = result.1;
                    }
                }
                if result.1 <= lower {
                    return Some(result);
                }
            } else {
                continue;
            }
        }

        best_node.map(|node| (node, best_value))
    }

    fn search(&mut self, board: &Board, search_limits: &SearchLimits) -> Option<SearchResult> {
        let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();

        let result = self.alpha_beta_max(
            &Node::new(board.clone(), &vec![], 0, None),
            search_limits.depth,
            &board.get_turn(),
            i32::MIN,
            i32::MAX,
        )?;

        let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();

        self.search_result.time = end - start;
        self.search_result.nps =
            ((self.search_result.node_count as f64) / self.search_result.time.as_secs_f64()) as f32;
        self.search_result.best_move = Some(result.0.moves[0].clone());
        self.search_result.pv = result.0.moves;
        self.search_result.eval = result.1;
        Some(self.search_result.clone())
    }

    pub fn best_move(
        &mut self,
        board: &Board,
        search_limits: &SearchLimits,
    ) -> Option<SearchResult> {
        self.search_result = SearchResult::default();
        if let Some(ref opening_book) = self.opening_book {
            opening_book
                .get_best_move(board)
                .map(|best_move| {
                    SearchResult::new(1, Duration::new(0, 0), 0.0, Some(best_move), 0, &Vec::new())
                })
                .or_else(|| self.search(board, search_limits))
        } else {
            self.search(board, search_limits)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use googletest::prelude::*;

    #[gtest]
    fn test_metrics_node_count_at_depth_2() -> Result<()> {
        let mut search = Search::new();

        let result = search.best_move(&Board::from_basic_board(), &SearchLimits::new(2));

        assert_that!(
            dbg!(result),
            some(field!(&SearchResult.node_count, le(400)))
        );

        Ok(())
    }
}
