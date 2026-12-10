use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use crate::{
    solutions::day10::{Tile, grid::Grid},
    util::grid::GridCell,
};

#[derive(Eq, PartialEq)]
struct State {
    robots: Vec<GridCell>,
    g: usize,
    h: usize,
}

pub fn find_fewest_instructions_synced(grid: &Grid, robots: &[GridCell]) -> Option<usize> {
    find_fewest_instructions(grid, robots, generate_successors_synced, compute_h_synced)
}

pub fn find_fewest_instructions_individual(grid: &Grid, robots: &[GridCell]) -> Option<usize> {
    find_fewest_instructions(
        grid,
        robots,
        generate_successors_individual,
        compute_h_individual,
    )
}

fn find_fewest_instructions<FSuccessor, FHeuristic>(
    grid: &Grid,
    robots: &[GridCell],
    successors: FSuccessor,
    heuristic: FHeuristic,
) -> Option<usize>
where
    FSuccessor: Fn(&Grid, &[GridCell]) -> Vec<Vec<GridCell>>,
    FHeuristic: Fn(&HashMap<GridCell, usize>, &[GridCell]) -> Option<usize>,
{
    let shelter_distances = compute_shelter_distances(grid);

    let mut start_robots = robots.to_vec();
    sort_robots(&mut start_robots);

    let mut best_g = HashMap::new();
    let mut open: BinaryHeap<State> = BinaryHeap::new();

    best_g.insert(start_robots.clone(), 0);

    open.push(State {
        h: heuristic(&shelter_distances, &start_robots)?,
        robots: start_robots,
        g: 0,
    });

    while let Some(current) = open.pop() {
        if best_g
            .get(&current.robots)
            .is_some_and(|&best| best < current.g)
        {
            continue;
        }

        if are_all_sheltered(grid, &current.robots) {
            return Some(current.g);
        }

        for successor in successors(grid, &current.robots) {
            if best_g
                .get(&successor)
                .is_some_and(|&best| best <= current.g + 1)
            {
                continue;
            }

            let Some(h) = heuristic(&shelter_distances, &successor) else {
                continue;
            };

            best_g.insert(successor.clone(), current.g + 1);

            open.push(State {
                robots: successor,
                g: current.g + 1,
                h,
            });
        }
    }

    None
}

fn compute_shelter_distances(grid: &Grid) -> HashMap<GridCell, usize> {
    let mut resolved = HashMap::new();
    let mut to_visit = VecDeque::new();

    for shelter in grid.get_shelters() {
        resolved.insert(shelter, 0);
        to_visit.push_back(shelter);
    }

    while let Some(cell) = to_visit.pop_front() {
        for neighbour in get_neighbors(grid, &cell) {
            if !resolved.contains_key(&neighbour) {
                resolved.insert(neighbour, resolved[&cell] + 1);
                to_visit.push_back(neighbour);
            }
        }
    }

    resolved
}

fn compute_h_synced(
    shelter_distances: &HashMap<GridCell, usize>,
    robots: &[GridCell],
) -> Option<usize> {
    robots
        .iter()
        .map(|robot| shelter_distances.get(robot).copied())
        .max()
        .flatten()
}

fn compute_h_individual(
    shelter_distances: &HashMap<GridCell, usize>,
    robots: &[GridCell],
) -> Option<usize> {
    robots
        .iter()
        .map(|robot| shelter_distances.get(robot).copied())
        .sum()
}

fn are_all_sheltered(grid: &Grid, robots: &[GridCell]) -> bool {
    robots.iter().all(|&robot| {
        grid.get_cell(robot)
            .is_some_and(|tile| tile == Tile::Shelter)
    })
}

fn generate_successors_synced(grid: &Grid, robots: &[GridCell]) -> Vec<Vec<GridCell>> {
    [(1, 0), (0, 1), (-1, 0), (0, -1)]
        .into_iter()
        .filter_map(|(delta_x, delta_y)| {
            robots
                .iter()
                .map(|robot| {
                    let next_cell = GridCell {
                        x: robot.x.checked_add_signed(delta_x)?,
                        y: robot.y.checked_add_signed(delta_y)?,
                    };

                    if matches!(grid.get_cell(next_cell), Some(Tile::Path | Tile::Shelter)) {
                        Some(next_cell)
                    } else {
                        Some(*robot)
                    }
                })
                .collect()
        })
        .collect()
}

fn generate_successors_individual(grid: &Grid, robots: &[GridCell]) -> Vec<Vec<GridCell>> {
    robots
        .iter()
        .enumerate()
        .flat_map(move |(robot_index, robot)| {
            get_neighbors(grid, robot)
                .filter(|next_cell| !robots.contains(next_cell))
                .map(move |next_cell| {
                    let mut successor = robots.to_vec();
                    successor[robot_index] = next_cell;
                    sort_robots(&mut successor);
                    successor
                })
        })
        .collect()
}

fn get_neighbors(grid: &Grid, cell: &GridCell) -> impl Iterator<Item = GridCell> {
    [(1, 0), (0, 1), (-1, 0), (0, -1)]
        .into_iter()
        .filter_map(|(delta_x, delta_y)| {
            Some(GridCell {
                x: cell.x.checked_add_signed(delta_x)?,
                y: cell.y.checked_add_signed(delta_y)?,
            })
        })
        .filter(|&cell| matches!(grid.get_cell(cell), Some(Tile::Path | Tile::Shelter)))
}

fn sort_robots(robots: &mut [GridCell]) {
    robots.sort_unstable_by_key(|cell| (cell.x, cell.y));
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        (other.g + other.h).cmp(&(self.g + self.h))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use crate::solutions::day10::parse;

    #[test]
    fn find_fewest_instructions_individual() {
        let grid_state = parse::parse_grids(
            "###################\n\
            #@#...#@....#@....#\n\
            #.#.#.#.###.#.#####\n\
            #...#.#.#.#.#.#...#\n\
            #.#####.#.#.#.#.#.#\n\
            #....S#...#S#...#S#\n\
            ###################",
        )
        .unwrap()
        .into_iter()
        .next()
        .unwrap();

        let result =
            super::find_fewest_instructions_individual(&grid_state.grid, &grid_state.robots)
                .unwrap();

        assert_eq!(result, 28);
    }

    #[test]
    fn find_fewest_instructions_synced() {
        let grid_state = parse::parse_grids(
            "###################\n\
            #@#...#@....#@....#\n\
            #.#.#.#.###.#.#####\n\
            #...#.#.#.#.#.#...#\n\
            #.#####.#.#.#.#.#.#\n\
            #....S#...#S#...#S#\n\
            ###################",
        )
        .unwrap()
        .into_iter()
        .next()
        .unwrap();

        let result =
            super::find_fewest_instructions_synced(&grid_state.grid, &grid_state.robots).unwrap();

        assert_eq!(result, 21);
    }
}
