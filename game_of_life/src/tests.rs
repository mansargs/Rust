
use super::*;

#[test]
fn test_grid_initialization() {
    let grid = Grid::new(3, 4);

    assert_eq!(grid.width, 4);
    assert_eq!(grid.height, 3);
    assert_eq!(grid.grid.len(), 12);
    assert!(grid.grid.iter().all(|&cell| cell == Cell::Dead));
}

#[test]
fn test_neighbors_of_center_cell() {
    let grid = Grid::new(3, 3);

    let neighbors = grid.neighbors(1, 1).unwrap();

    assert_eq!(neighbors.len(), 8);
}

#[test]
fn test_neighbors_of_corner_cell() {
    let grid = Grid::new(3, 3);

    let neighbors = grid.neighbors(0, 0).unwrap();

    assert_eq!(neighbors.len(), 3);
}

#[test]
fn test_neighbors_of_edge_cell() {
    let grid = Grid::new(3, 3);

    let neighbors = grid.neighbors(1, 0).unwrap();

    assert_eq!(neighbors.len(), 5);
}

#[test]
fn test_neighbors_of_single_cell_grid() {
    let grid = Grid::new(1, 1);

    let neighbors = grid.neighbors(0, 0).unwrap();

    assert!(neighbors.is_empty());
}

#[test]
fn test_neighbors_out_of_bounds() {
    let grid = Grid::new(3, 3);

    assert!(grid.neighbors(-1, 0).is_none());
    assert!(grid.neighbors(0, -1).is_none());
    assert!(grid.neighbors(3, 0).is_none());
    assert!(grid.neighbors(0, 3).is_none());
}

#[test]
fn test_count_alive_neighbors() {
    let neighbors = [
        &Cell::Alive,
        &Cell::Dead,
        &Cell::Alive,
        &Cell::Dead,
        &Cell::Alive,
    ];

    assert_eq!(Grid::count_alive_neighbors(&neighbors), 3);
}

#[test]
fn test_alive_cell_dies_with_fewer_than_two_neighbors() {
    assert_eq!(
        Grid::next_cell_state(Cell::Alive, 0),
        Cell::Dead
    );
    assert_eq!(
        Grid::next_cell_state(Cell::Alive, 1),
        Cell::Dead
    );
}

#[test]
fn test_alive_cell_survives_with_two_or_three_neighbors() {
    assert_eq!(
        Grid::next_cell_state(Cell::Alive, 2),
        Cell::Alive
    );
    assert_eq!(
        Grid::next_cell_state(Cell::Alive, 3),
        Cell::Alive
    );
}

#[test]
fn test_alive_cell_dies_with_more_than_three_neighbors() {
    assert_eq!(
        Grid::next_cell_state(Cell::Alive, 4),
        Cell::Dead
    );
    assert_eq!(
        Grid::next_cell_state(Cell::Alive, 8),
        Cell::Dead
    );
}

#[test]
fn test_dead_cell_becomes_alive_with_three_neighbors() {
    assert_eq!(
        Grid::next_cell_state(Cell::Dead, 3),
        Cell::Alive
    );
}

#[test]
fn test_dead_cell_stays_dead_with_other_neighbor_counts() {
    for count in [0, 1, 2, 4, 5, 6, 7, 8] {
        assert_eq!(
            Grid::next_cell_state(Cell::Dead, count),
            Cell::Dead,
            "Expected dead cell to remain dead with {count} alive neighbors"
        );
    }
}

#[test]
fn test_block_pattern_is_stable() {
    // A 2x2 block of live cells should remain unchanged.
    let mut grid = Grid::new(4, 4);

    // Row 1
    grid.grid[1 * 4 + 1] = Cell::Alive;
    grid.grid[1 * 4 + 2] = Cell::Alive;

    // Row 2
    grid.grid[2 * 4 + 1] = Cell::Alive;
    grid.grid[2 * 4 + 2] = Cell::Alive;

    let original = grid.grid.clone();

    grid.next_generation();

    assert_eq!(grid.grid, original);
}

#[test]
fn test_blinker_oscillates() {
    // A horizontal line becomes vertical after one generation.
    let mut grid = Grid::new(5, 5);

    grid.grid[2 * 5 + 1] = Cell::Alive;
    grid.grid[2 * 5 + 2] = Cell::Alive;
    grid.grid[2 * 5 + 3] = Cell::Alive;

    grid.next_generation();

    // Vertical line in column 2.
    for y in 0..5 {
        for x in 0..5 {
            let expected = if x == 2 && (1..=3).contains(&y) {
                Cell::Alive
            } else {
                Cell::Dead
            };

            assert_eq!(grid.grid[y * 5 + x], expected);
        }
    }

    grid.next_generation();

    // The pattern returns to its original horizontal orientation.
    for y in 0..5 {
        for x in 0..5 {
            let expected = if y == 2 && (1..=3).contains(&x) {
                Cell::Alive
            } else {
                Cell::Dead
            };

            assert_eq!(grid.grid[y * 5 + x], expected);
        }
    }
}

#[test]
fn test_isolated_alive_cell_dies() {
    let mut grid = Grid::new(3, 3);

    grid.grid[1 * 3 + 1] = Cell::Alive;

    grid.next_generation();

    assert!(grid.grid.iter().all(|&cell| cell == Cell::Dead));
}
