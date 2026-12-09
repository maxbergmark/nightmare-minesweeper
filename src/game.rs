use iced::time::Instant;
use rand::prelude::IteratorRandom;
use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

use itertools::Itertools;

pub struct Game {
    state: GameState,
    cells: HashMap<Index, Cell>,
    rows: i32,
    cols: i32,
    base_redraw: Duration,
    pub mines: i32,
    pub game_start: Instant,
    pub next_shuffle: Instant,
    pub last_event: Instant,
}

pub enum GameState {
    Win,
    Playing,
    Loss,
}

// pub struct Row(i32);
// pub struct Col(i32);
#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub struct Index {
    row: i32,
    col: i32,
}

impl From<(i32, i32)> for Index {
    fn from((row, col): (i32, i32)) -> Self {
        Self { row, col }
    }
}

impl Index {
    fn neighbors(&self, rows: i32, cols: i32) -> impl Iterator<Item = Index> {
        let row = self.row;
        let col = self.col;
        [
            Index::from((row - 1, col - 1)),
            Index::from((row - 1, col)),
            Index::from((row - 1, col + 1)),
            Index::from((row, col - 1)),
            Index::from((row, col + 1)),
            Index::from((row + 1, col - 1)),
            Index::from((row + 1, col)),
            Index::from((row + 1, col + 1)),
        ]
        .into_iter()
        .filter(move |Index { row, col: _ }| *row >= 0 && *row < rows)
        .filter(move |Index { row: _, col }| *col >= 0 && *col < cols)
    }
}

#[derive(PartialEq, Eq)]
pub enum CellState {
    Mine,
    Neighbor(u32),
    Empty,
}

pub struct Cell {
    pub state: CellState,
    pub clicked: bool,
    pub revealed: bool,
    pub marked: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            state: CellState::Empty,
            clicked: false,
            revealed: false,
            marked: false,
        }
    }
}

impl Game {
    pub fn new(rows: i32, cols: i32, mines: i32, base_redraw: Duration) -> Self {
        let mines = mines.min(rows * cols);
        let mut rng = rand::rng();
        let mine_positions = (0..rows)
            .cartesian_product(0..cols)
            .map(Index::from)
            .sample(&mut rng, mines as usize);
        let cells: HashMap<_, _> = (0..rows)
            .cartesian_product(0..cols)
            .map(|(row, col)| (Index { row, col }, Cell::default()))
            .collect();

        let next_shuffle = Instant::now() + base_redraw;
        let last_event = Instant::now();
        let game_start = last_event;
        let state = GameState::Playing;

        let mut game = Self {
            state,
            cells,
            rows,
            cols,
            mines,
            game_start,
            next_shuffle,
            last_event,
            base_redraw,
        };

        for p in mine_positions {
            game.place_mine(p);
        }

        game
    }

    fn place_mine(&mut self, p: Index) {
        // println!("Placing mine: {:?}", p);
        self.cells.get_mut(&p).unwrap().state = CellState::Mine;
        for n in p.neighbors(self.rows, self.cols) {
            let neighbor = self.cells.get_mut(&n).unwrap();
            match &mut neighbor.state {
                CellState::Mine => {}
                CellState::Neighbor(n) => *n += 1,
                CellState::Empty => neighbor.state = CellState::Neighbor(1),
            }
        }
    }

    pub fn rows(&self) -> impl Iterator<Item = impl Iterator<Item = (Index, &Cell)>> {
        (0..self.rows).map(|row| {
            (0..self.cols)
                .map(move |col| Index { row, col })
                .map(|p| (p, self.cells.get(&p).unwrap()))
        })
    }

    #[allow(unused)]
    pub fn cells(&self) -> impl Iterator<Item = Index> {
        (0..self.rows)
            .cartesian_product(0..self.cols)
            .map(Index::from)
    }

    pub fn clicked(&self) -> impl Iterator<Item = Index> {
        (0..self.rows)
            .cartesian_product(0..self.cols)
            .map(Index::from)
            .filter(|p| self.cells[p].clicked)
    }

    pub fn marked(&self) -> impl Iterator<Item = Index> {
        (0..self.rows)
            .cartesian_product(0..self.cols)
            .map(Index::from)
            .filter(|p| self.cells[p].marked && self.cells[p].state == CellState::Mine)
    }

    pub fn click(&mut self, index: Index) -> Option<GameState> {
        // println!("clicking: {:?}", index);
        let cell = self.cells.get_mut(&index).unwrap();
        if cell.revealed {
            return None;
        }
        cell.clicked = true;
        cell.revealed = true;

        if cell.state == CellState::Mine {
            self.state = GameState::Loss;
            Some(GameState::Loss)
        } else {
            self.reshuffle();
            None
        }
    }

    pub fn mark(&mut self, index: Index) -> Option<GameState> {
        // println!("marking: {:?}", index);
        let cell = self.cells.get_mut(&index).unwrap();
        if cell.state != CellState::Mine && self.last_event.elapsed() < Duration::from_millis(200) {
            return None;
        }
        if cell.revealed {
            return None;
        }
        cell.marked = true;
        let state = if cell.state != CellState::Mine {
            self.state = GameState::Loss;
            Some(GameState::Loss)
        } else if self.marked().count() == self.mines as usize {
            self.state = GameState::Win;
            Some(GameState::Win)
        } else {
            None
        };
        self.next_shuffle = self.last_event + self.reshuffle_time();
        state
    }

    fn reveal_recursive(&mut self, index: Index) {
        let mut seen = HashSet::new();
        let mut stack = Vec::new();
        stack.push(index);
        while let Some(p) = stack.pop() {
            // println!("checking: {:?}", p);
            if seen.contains(&p) {
                continue;
            }
            seen.insert(p);
            let cell = self.cells.get_mut(&p).unwrap();
            cell.revealed = true;
            if cell.state == CellState::Empty {
                for n in p.neighbors(self.rows, self.cols) {
                    stack.push(n);
                }
            }
        }
    }

    fn reshuffle_time(&self) -> Duration {
        let progress = self.marked().count() as f32 / self.mines as f32;
        self.base_redraw.mul_f32((-2.0 * progress).exp())
    }

    pub fn reshuffle(&mut self) {
        let clicks: HashSet<_> = self.clicked().collect();
        let marks: HashSet<_> = self.marked().collect();
        let remaining_mines = self.mines as usize - marks.len();

        let mut rng = rand::rng();
        let mine_positions = (0..self.rows)
            .cartesian_product(0..self.cols)
            .map(Index::from)
            .filter(|p| !clicks.contains(p) && !marks.contains(p))
            .sample(&mut rng, remaining_mines);

        self.cells = (0..self.rows)
            .cartesian_product(0..self.cols)
            .map(|(row, col)| (Index { row, col }, Cell::default()))
            .collect();

        for p in mine_positions {
            self.place_mine(p);
        }

        for p in marks {
            self.cells.get_mut(&p).unwrap().marked = true;
            self.place_mine(p);
        }

        for p in clicks {
            let cell = self.cells.get_mut(&p).unwrap();
            cell.clicked = true;
            cell.revealed = true;
            if cell.state == CellState::Empty {
                self.reveal_recursive(p);
            }
        }
        self.last_event = Instant::now();
        self.next_shuffle = self.last_event + self.reshuffle_time();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate() {
        for _ in 0..100 {
            let rows = 20;
            let cols = 20;
            let mines = 40;
            let click = Index::from((0, 0));
            let mut game = Game::new(rows, cols, mines, Duration::from_secs(5));
            if game.cells[&click].state != CellState::Mine {
                game.click(click);
            } else {
                game.mark(click);
            }
            game.reshuffle();
            for cell in game.cells() {
                if let CellState::Neighbor(n) = game.cells[&cell].state {
                    let mines = cell
                        .neighbors(rows, cols)
                        .filter(|p| game.cells[p].state == CellState::Mine)
                        .count();
                    assert_eq!(n, mines as u32);
                }
            }
        }
    }
}
