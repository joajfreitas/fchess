use bit_iter::BitIter;

use crate::board::Board;
use crate::piece::{COLORED_PIECE_TYPES, ColoredPieceType, PieceType};
use crate::side::Side;

#[derive(Debug, Clone)]
pub struct Eval {
    piece_value: [i32; 14],
    pawn_table: [i32; 64],
    knight_table: [i32; 64],
    bishop_table: [i32; 64],
    rook_table: [i32; 64],
    queen_table: [i32; 64],
    king_middle_table: [i32; 64],
    king_end_table: [i32; 64],
}

impl Eval {
    #[rustfmt::skip]
    pub fn new() -> Self {
        Self {
            piece_value: [
                100, 500, 320, 330, 900, 20000, -100, -500, -320, -330, -900, -20000, 0, 0,
            ],
            pawn_table: [
                 0,  0,   0,   0,   0,   0,  0,  0, //
                50, 50,  50,  50,  50,  50, 50, 50, //
                10, 10,  20,  30,  30,  20, 10, 10, //
                 5,  5,  10,  25,  25,  10,  5,  5, //
                 0,  0,   0,  20,  20,   0,  0,  0, //
                 5, -5, -10,   0,   0, -10, -5,  5, //
                 5, 10,  10, -20, -20,  10, 10,  5, //
                 0,  0,   0,   0,   0,   0,  0,  0, //
            ],
            knight_table: [
                -50, -40, -30, -30, -30, -30, -40, -50, //
                -40, -20,   0,   0,   0,   0, -20, -40, //
                -30,   0,  10,  15,  15,  10,   0, -30, //
                -30,   5,  15,  20,  20,  15,   5, -30, //
                -30,   0,  15,  20,  20,  15,   0, -30, //
                -30,   5,  10,  15,  15,  10,   5, -30, //
                -40, -20,   0,   5,   5,   0, -20, -40, //
                -50, -40, -30, -30, -30, -30, -40, -50, //
            ],
            bishop_table: [
                -20, -10, -10, -10, -10, -10, -10, -20, //
                -10,   0,   0,   0,   0,   0,   0, -10, //
                -10,   0,   5,  10,  10,   5,   0, -10, //
                -10,   5,   5,  10,  10,   5,   5, -10, //
                -10,   0,  10,  10,  10,  10,   0, -10, //
                -10,  10,  10,  10,  10,  10,  10, -10, //
                -10,   5,   0,   0,   0,   0,   5, -10, //
                -20, -10, -10, -10, -10, -10, -10, -20, //
            ],
            rook_table: [
                 0,  0,  0,  0,  0,  0,  0,  0, //
                 5, 10, 10, 10, 10, 10, 10,  5, //
                -5,  0,  0,  0,  0,  0,  0, -5, //
                -5,  0,  0,  0,  0,  0,  0, -5, //
                -5,  0,  0,  0,  0,  0,  0, -5, //
                -5,  0,  0,  0,  0,  0,  0, -5, //
                -5,  0,  0,  0,  0,  0,  0, -5, //
                 0,  0,  0,  5,  5,  0,  0,  0, //
            ],
            queen_table: [
                -20, -10, -10, -5, -5, -10, -10, -20, //
                -10,   0,   0,  0,  0,   0,   0, -10, //
                -10,   0,   5,  5,  5,   5,   0, -10, //
                 -5,   0,   5,  5,  5,   5,   0,  -5, //
                  0,   0,   5,  5,  5,   5,   0,  -5, //
                -10,   5,   5,  5,  5,   5,   0, -10, //
                -10,   0,   5,  0,  0,   0,   0, -10, //
                -20, -10, -10, -5, -5, -10, -10, -20, //
            ],
            king_middle_table: [
                -30, -40, -40, -50, -50, -40, -40, -30, //
                -30, -40, -40, -50, -50, -40, -40, -30, //
                -30, -40, -40, -50, -50, -40, -40, -30, //
                -30, -40, -40, -50, -50, -40, -40, -30, //
                -20, -30, -30, -40, -40, -30, -30, -20, //
                -10, -20, -20, -20, -20, -20, -20, -10, //
                 20,  20,   0,   0,   0,   0,  20,  20, //
                 20,  30,  10,   0,   0,  10,  30,  20, //
            ],
            king_end_table: [
                -50, -40, -30, -20, -20, -30, -40, -50, //
                -30, -20, -10,   0,   0, -10, -20, -30, //
                -30, -10,  20,  30,  30,  20, -10, -30, //
                -30, -10,  30,  40,  40,  30, -10, -30, //
                -30, -10,  30,  40,  40,  30, -10, -30, //
                -30, -10,  20,  30,  30,  20, -10, -30, //
                -30, -30,   0,   0,   0,   0, -30, -30, //
                -50, -30, -30, -30, -30, -30, -30, -50, //
            ],
        }
    }

    fn piece_value(&self, piece_type: &ColoredPieceType, side: &Side) -> i32 {
        self.piece_value[*piece_type as usize] * if *side == Side::White { 1 } else { -1 }
    }

    fn piece_square_table(
        &self,
        index: usize,
        piece_type: &ColoredPieceType,
        side: &Side,
        end_game: bool,
    ) -> i32 {
        let index = if piece_type.is_black() {
            index
        } else {
            index ^ 56
        };
        let s = match ((*piece_type).try_into().unwrap(), end_game) {
            (PieceType::Pawn, _) => self.pawn_table[index],
            (PieceType::Rook, _) => self.rook_table[index],
            (PieceType::King, false) => self.king_middle_table[index],
            (PieceType::King, true) => self.king_end_table[index],
            (PieceType::Queen, _) => self.queen_table[index],
            (PieceType::Bishop, _) => self.bishop_table[index],
            (PieceType::Knight, _) => self.knight_table[index],
        };
        s * (if piece_type.side() == *side { 1 } else { -1 })
    }

    fn end_game(&self, board: &Board) -> bool {
        let white_queen = board.get_piece_mask(ColoredPieceType::WhiteQueen);
        let black_queen = board.get_piece_mask(ColoredPieceType::BlackQueen);

        let white_pawn = board.get_piece_mask(ColoredPieceType::WhitePawn);
        let white_bishop = board.get_piece_mask(ColoredPieceType::WhiteBishop);
        let white_knight = board.get_piece_mask(ColoredPieceType::WhiteKnight);
        let white_rook = board.get_piece_mask(ColoredPieceType::WhiteRook);

        let white_at_most_one_minor_piece = matches!(
            (
                white_pawn.count_ones() <= 1,
                white_bishop.count_ones() <= 1,
                white_knight.count_ones() <= 1,
                white_rook == 0,
            ),
            (false, true, true, true) | (true, false, true, true) | (true, true, false, true)
        );

        let black_pawn = board.get_piece_mask(ColoredPieceType::BlackPawn);
        let black_bishop = board.get_piece_mask(ColoredPieceType::BlackBishop);
        let black_knight = board.get_piece_mask(ColoredPieceType::BlackKnight);
        let black_rook = board.get_piece_mask(ColoredPieceType::BlackRook);

        let black_at_most_one_minor_piece = matches!(
            (
                black_pawn.count_ones() <= 1,
                black_bishop.count_ones() <= 1,
                black_knight.count_ones() <= 1,
                black_rook == 0,
            ),
            (false, true, true, true) | (true, false, true, true) | (true, true, false, true)
        );

        (white_queen == 0 || white_at_most_one_minor_piece)
            && (black_queen == 0 || black_at_most_one_minor_piece)
    }

    pub fn eval(&self, board: &Board) -> i32 {
        let end_game = self.end_game(board);
        let mut s: i32 = 0;
        for piece_type in COLORED_PIECE_TYPES {
            for i in BitIter::from(board.get_piece_mask(piece_type)) {
                s += self.piece_value(&piece_type, &board.get_turn())
                    + self.piece_square_table(i, &piece_type, &board.get_turn(), end_game);
            }
        }

        s
    }
}

impl Default for Eval {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use googletest::prelude::*;

    use crate::board_builder::BoardBuilder;
    use crate::mv;

    #[gtest]
    fn test_eval_initial_position_evals_to_zero() -> Result<()> {
        let eval = Eval::new();

        assert_that!(eval.eval(&Board::from_basic_board()), eq(0));

        Ok(())
    }

    #[gtest]
    fn test_eval_white_pawn_e2() -> Result<()> {
        let board = BoardBuilder::new()
            .with_piece("e2", ColoredPieceType::WhitePawn)
            .build();

        let eval = Eval::new();

        assert_that!(eval.eval(&board), eq(80));

        Ok(())
    }

    #[gtest]
    fn test_eval_black_pawn_e2() -> Result<()> {
        let board = BoardBuilder::new()
            .with_piece("e2", ColoredPieceType::BlackPawn)
            .build();

        let eval = Eval::new();

        assert_that!(eval.eval(&board), eq(-150));

        Ok(())
    }

    #[gtest]
    fn test_eval_white_knight_b1() -> Result<()> {
        let board = BoardBuilder::new()
            .with_piece("b1", ColoredPieceType::WhiteKnight)
            .build();

        let eval = Eval::new();

        assert_that!(eval.eval(&board), eq(280));

        Ok(())
    }

    #[gtest]
    fn test_eval_initial_white_pawn_moves() -> Result<()> {
        let basic_board_builder = BoardBuilder::new().with_basic_board();

        let e2e4 = basic_board_builder
            .with_move(&mv!("e2e4")?)?
            .with_turn(Side::White)
            .build();
        let h2h4 = basic_board_builder
            .with_move(&mv!("h2h4")?)?
            .with_turn(Side::White)
            .build();

        let eval = Eval::new();
        let e2e4_eval = eval.eval(&e2e4);
        let h2h4_eval = eval.eval(&h2h4);

        assert_that!(e2e4_eval, gt(0));
        assert_that!(e2e4_eval, gt(h2h4_eval));

        Ok(())
    }

    #[gtest]
    fn test_eval_initial_black_pawn_moves() -> Result<()> {
        let basic_board_builder = BoardBuilder::new()
            .with_basic_board()
            .with_move(&mv!("e2e4")?)?;

        let e7e5 = basic_board_builder
            .with_move(&mv!("e7e5")?)?
            .with_turn(Side::Black)
            .build();
        let h7h5 = basic_board_builder
            .with_move(&mv!("h7h5")?)?
            .with_turn(Side::Black)
            .build();

        let eval = Eval::new();
        let e7e5_eval = eval.eval(&e7e5);
        let h7h5_eval = eval.eval(&h7h5);

        assert_that!(e7e5_eval, eq(0));
        assert_that!(e7e5_eval, gt(h7h5_eval));

        Ok(())
    }

    #[gtest]
    fn test_eval_center_pawn_better_than_initial_position_pawn() -> Result<()> {
        let eval = Eval::new();

        let initial_position_pawn = BoardBuilder::new()
            .with_piece("e2", ColoredPieceType::WhitePawn)
            .build();
        let initial_position_pawn_eval = eval.eval(&initial_position_pawn);
        let center_pawn = BoardBuilder::new()
            .with_piece("e4", ColoredPieceType::WhitePawn)
            .build();
        let center_pawn_eval = eval.eval(&center_pawn);

        assert_that!(center_pawn_eval, gt(initial_position_pawn_eval));

        Ok(())
    }

    #[gtest]
    fn test_eval_mixed_position() -> Result<()> {
        let eval = Eval::new();

        let board = Board::from_fen("rnbqk1nr/pppp1ppp/8/4p3/4P3/8/PPPbNPPP/RNBQKB1R w KQkq - 0 1")
            .unwrap();

        assert_that!(eval.eval(&board), eq(-45));

        Ok(())
    }
}
