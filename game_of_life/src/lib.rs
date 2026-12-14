#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Dead,
    Alive,
}

pub struct Grid {
    height: u32,
    width: u32,
    grid: Vec<Cell>,
}

impl Grid {
    #[must_use]
    pub fn new(height: u32, width: u32) -> Self {
        Self {
            height,
            width,
            grid: vec![Cell::Dead; (width * height) as usize],
        }
    }

    pub fn set_alive(&mut self, x: u32, y: u32) {
        if x < self.width && y < self.height {
            let index = (y * self.width + x) as usize;
            self.grid[index] = Cell::Alive;
        }
    }

    fn neighbors(&self, x: i32, y: i32) -> Option<Vec<&Cell>> {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return None;
        }
        let mut neighbors = Vec::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = x + dx;
                let ny = y + dy;
                if nx >= 0 && ny >= 0 && nx < self.width as i32 && ny < self.height as i32 {
                    let index = ny as usize * self.width as usize + nx as usize;
                    neighbors.push(&self.grid[index]);
                }
            }
        }
        Some(neighbors)
    }

    fn count_alive_neighbors(neighbors: &[&Cell]) -> usize {
        neighbors
            .iter()
            .filter(|&&cell| matches!(cell, Cell::Alive))
            .count()
    }

    fn next_cell_state(cell: Cell, alive_neighbors: usize) -> Cell {
        match (cell, alive_neighbors) {
            (Cell::Alive, 0..=1) => Cell::Dead,
            (Cell::Alive, 2..=3) => Cell::Alive,
            (Cell::Alive, 4..) => Cell::Dead,
            (Cell::Dead, 3) => Cell::Alive,
            (Cell::Dead, _) => Cell::Dead,
        }
    }

    fn next_generation(&mut self) {
        let mut next = vec![Cell::Dead; self.grid.len()];
        for y in 0..self.height {
            for x in 0..self.width {
                let index = (y * self.width + x) as usize;
                let neighbors = self
                    .neighbors(x as i32, y as i32)
                    .expect("Cell coordinates should be valid");
                let alive_count = Self::count_alive_neighbors(&neighbors);
                next[index] = Self::next_cell_state(self.grid[index], alive_count);
            }
        }
        self.grid = next;
    }

    fn display(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let index = (y * self.width + x) as usize;

                match self.grid[index] {
                    Cell::Alive => print!("O "),
                    Cell::Dead => print!(". "),
                }
            }
            println!();
        }
        println!();
    }

    pub fn run_simulation(&mut self, generations: usize) {
        for generation in 1..=generations {
            println!("Generation {}", generation);
            self.display();
            self.next_generation();
        }
        println!("Generation {}", generations + 1);
        self.display();
    }
}

fn main() {
    let mut grid = Grid::new(5, 5);

    // A vertical blinker.
    grid.set_alive(2, 1);
    grid.set_alive(2, 2);
    grid.set_alive(2, 3);

    grid.run_simulation(4);
}
