use std::{
    collections::{HashMap, VecDeque},
    str::FromStr,
};

pub fn part1(input: &str) -> String {
    let maps = parse_input(input).unwrap();

    let mut scores = Vec::new();

    for (tile_map, entity_map) in maps {
        let robot_positions = entity_map
            .iter()
            .enumerate()
            .flat_map(|(row_idx, row)| {
                row.iter().enumerate().filter_map(move |(col_idx, entity)| {
                    if let Some(Entity::Robots) = entity {
                        Some((row_idx, col_idx))
                    } else {
                        None
                    }
                })
            })
            .collect::<Vec<_>>();

        let result = multi_robot_paths(&tile_map, robot_positions).unwrap();

        scores.push(score_paths(&result));
    }

    scores.iter().product::<usize>().to_string()
}

pub fn part2(input: &str) -> String {
    todo!()
}

enum BackgroundTile {
    Crystal,
    Path,
    Shelter,
}

enum Entity {
    Robots,
}

impl FromStr for BackgroundTile {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.chars().next() {
            Some('#') => Ok(BackgroundTile::Crystal),
            // All robots start on path tile
            Some('.') | Some('@') => Ok(BackgroundTile::Path),
            Some('S') => Ok(BackgroundTile::Shelter),
            _ => Err(format!("Unknown background tile: {}", s)),
        }
    }
}

impl FromStr for Entity {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.chars().next() {
            Some('@') => Ok(Entity::Robots),
            _ => Err(format!("Unknown entity: {}", s)),
        }
    }
}

type Maps = (Vec<Vec<BackgroundTile>>, Vec<Vec<Option<Entity>>>);

fn parse_input(input: &str) -> Result<Vec<Maps>, String> {
    let regions = input.split("\n\n");
    let mut results = Vec::new();

    for region in regions {
        let mut tile_map = Vec::new();
        let mut entity_map = Vec::new();
        for line in region.lines() {
            let mut tile_row = Vec::new();
            let mut entity_row = Vec::new();
            for ch in line.chars() {
                let tile = BackgroundTile::from_str(&ch.to_string())?;
                tile_row.push(tile);
                let entity = Entity::from_str(&ch.to_string()).ok();
                entity_row.push(entity);
            }
            tile_map.push(tile_row);
            entity_map.push(entity_row);
        }
        results.push((tile_map, entity_map));
    }
    // Return all regions' maps
    if results.is_empty() {
        Err("No regions found".to_string())
    } else {
        Ok(results)
    }
}

#[derive(Clone, Eq, Hash, PartialEq)]
struct RobotState {
    positions: Vec<(usize, usize)>,
    settled: Vec<bool>,
}

/// Find minimum-total-move paths, solving disconnected robot groups independently.
///
/// Each returned path includes its robot's starting position and ends when
/// that robot enters a shelter. Paths retain the input robot order.
fn multi_robot_paths(
    tile_map: &[Vec<BackgroundTile>],
    robot_positions: Vec<(usize, usize)>,
) -> Option<Vec<Vec<(usize, usize)>>> {
    let mut components: HashMap<(usize, usize), usize> = HashMap::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();

    for (index, &start) in robot_positions.iter().enumerate() {
        if let Some(&component) = components.get(&start) {
            groups[component].push(index);
            continue;
        }

        if !matches!(
            tile_map.get(start.0).and_then(|row| row.get(start.1)),
            Some(BackgroundTile::Path | BackgroundTile::Shelter)
        ) {
            return None;
        }

        let component = groups.len();
        groups.push(vec![index]);
        components.insert(start, component);
        let mut queue = VecDeque::from([start]);

        while let Some((row, col)) = queue.pop_front() {
            let neighbors = [
                row.checked_sub(1).map(|row| (row, col)),
                row.checked_add(1).map(|row| (row, col)),
                col.checked_sub(1).map(|col| (row, col)),
                col.checked_add(1).map(|col| (row, col)),
            ];
            for position in neighbors.into_iter().flatten() {
                if components.contains_key(&position)
                    || !matches!(
                        tile_map.get(position.0).and_then(|row| row.get(position.1)),
                        Some(BackgroundTile::Path | BackgroundTile::Shelter)
                    )
                {
                    continue;
                }
                components.insert(position, component);
                queue.push_back(position);
            }
        }
    }

    if groups.is_empty() {
        return None;
    }

    let mut paths = vec![Vec::new(); robot_positions.len()];
    for group in groups {
        // Walls prevent collisions between components, so their moves need
        // not be interleaved in a joint search.
        let positions = group.iter().map(|&index| robot_positions[index]).collect();
        let group_paths = connected_robot_paths(tile_map, positions)?;
        for (index, path) in group.into_iter().zip(group_paths) {
            paths[index] = path;
        }
    }
    Some(paths)
}

/// Search one connected group by moving one unsettled robot at a time.
fn connected_robot_paths(
    tile_map: &[Vec<BackgroundTile>],
    robot_positions: Vec<(usize, usize)>,
) -> Option<Vec<Vec<(usize, usize)>>> {
    let is_walkable = |(row, col): (usize, usize)| {
        matches!(
            tile_map.get(row).and_then(|row| row.get(col)),
            Some(BackgroundTile::Path | BackgroundTile::Shelter)
        )
    };
    let is_shelter = |position: (usize, usize)| {
        matches!(
            tile_map.get(position.0).and_then(|row| row.get(position.1)),
            Some(BackgroundTile::Shelter)
        )
    };

    // Reject malformed starts before the search: every robot must be on a
    // distinct walkable tile.
    if robot_positions.is_empty()
        || robot_positions
            .iter()
            .any(|&position| !is_walkable(position))
        || robot_positions
            .iter()
            .enumerate()
            .any(|(index, position)| robot_positions[..index].contains(position))
    {
        return None;
    }

    let shelter_count = tile_map
        .iter()
        .flatten()
        .filter(|tile| matches!(tile, BackgroundTile::Shelter))
        .count();
    // Every robot needs its own shelter because settled shelters stay reserved.
    if shelter_count < robot_positions.len() {
        return None;
    }

    let robot_count = robot_positions.len();
    let start = RobotState {
        settled: robot_positions
            .iter()
            .map(|&position| is_shelter(position))
            .collect(),
        positions: robot_positions,
    };
    if start.settled.iter().all(|&settled| settled) {
        return Some(
            start
                .positions
                .into_iter()
                .map(|position| vec![position])
                .collect(),
        );
    }

    let mut queue = VecDeque::from([start.clone()]);
    let mut parents = HashMap::from([(start.clone(), None)]);
    let mut goal = None;

    while let Some(state) = queue.pop_front() {
        for (index, &(row, col)) in state.positions.iter().enumerate() {
            // A robot stops permanently after entering a shelter.
            if state.settled[index] {
                continue;
            }

            let neighbors = [
                row.checked_sub(1).map(|next_row| (next_row, col)),
                row.checked_add(1).map(|next_row| (next_row, col)),
                col.checked_sub(1).map(|next_col| (row, next_col)),
                col.checked_add(1).map(|next_col| (row, next_col)),
            ];

            for neighbor in neighbors.into_iter().flatten() {
                // A move must stay on the map and cannot enter another robot's tile.
                if !is_walkable(neighbor)
                    || state
                        .positions
                        .iter()
                        .enumerate()
                        .any(|(other, &position)| other != index && position == neighbor)
                {
                    continue;
                }

                let mut next_state = state.clone();
                next_state.positions[index] = neighbor;
                next_state.settled[index] = is_shelter(neighbor);

                // Avoid revisiting equivalent joint positions.
                if parents.contains_key(&next_state) {
                    continue;
                }
                parents.insert(next_state.clone(), Some(state.clone()));
                // Stop as soon as every robot has claimed a shelter.
                if next_state.settled.iter().all(|&settled| settled) {
                    goal = Some(next_state);
                    break;
                }
                queue.push_back(next_state);
            }
            if goal.is_some() {
                break;
            }
        }
        if goal.is_some() {
            break;
        }
    }

    let mut state = goal?;
    let mut states = vec![state.clone()];
    while let Some(Some(parent)) = parents.get(&state) {
        state = parent.clone();
        states.push(state.clone());
    }
    states.reverse();

    let mut paths = vec![Vec::new(); robot_count];
    for state in states {
        for (index, &position) in state.positions.iter().enumerate() {
            if paths[index].last() != Some(&position) {
                paths[index].push(position);
            }
        }
    }
    Some(paths)
}

fn score_paths(paths: &[Vec<(usize, usize)>]) -> usize {
    paths.iter().map(|path| path.len() - 1).sum()
}
