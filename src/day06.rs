use std::collections::{HashMap, HashSet, VecDeque};

pub fn part1(input: &str) -> String {
    let nodes = parse_input(input).unwrap();

    // Find the four corners
    let corners = nodes
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect::<Vec<u16>>();

    // Use BFS queue to map out the lengths to each corner
    let mut longest = HashMap::new();
    for &corner in &corners {
        let mut distances = HashMap::new();
        for &node in nodes.keys() {
            if node != corner {
                if let Some(distance) = distance_between_nodes(&nodes, corner, node) {
                    distances.insert(node, distance);
                }
            }
        }
        // Update the longest distances for each node from this corner
        for (node, distance) in distances {
            longest
                .entry(node)
                .and_modify(|max: &mut u16| *max = (*max).max(distance))
                .or_insert(distance);
        }
    }

    // Of the longest distances from each non-corner node to any corner, find the shortest one
    let mut shortest = longest.into_iter().collect::<Vec<(u16, u16)>>();
    shortest.sort_unstable_by(|(_, distance1), (_, distance2)| distance1.cmp(distance2));

    // That is the middle :)
    let middle = shortest.first().unwrap().0;

    middle.to_string()
}

pub fn part2(input: &str) -> String {
    let nodes = parse_input(input).unwrap();

    let grid = build_grid(&nodes);

    let light_one = (47, 30);
    let light_two = (29, 59);
    let light_three = (56, 35);

    let transforms: Vec<fn((i32, i32)) -> (i32, i32)> = vec![
        |(x, y)| (x, y),
        |(x, y)| (x, -y),
        |(x, y)| (-x, y),
        |(x, y)| (-x, -y),
        |(x, y)| (y, x),
        |(x, y)| (y, -x),
        |(x, y)| (-y, x),
        |(x, y)| (-y, -x),
    ];

    // Brute-force approach to find the optimal placement of lights on the grid.
    // Try each transform, offset each value such that light #1 is in place,
    // then check if the other lights can be placed accordingly.

    for transform in &transforms {
        let mut cloned_grid = grid.clone();
        for (x, y) in cloned_grid.values_mut() {
            (*x, *y) = transform((*x, *y));
        }

        let offset_for_light_one = cloned_grid
            .get(&1)
            .map(|&(x, y)| (light_one.0 - x, light_one.1 - y))
            .unwrap();

        // Reapply the offset to all nodes
        for (x, y) in cloned_grid.values_mut() {
            *x += offset_for_light_one.0;
            *y += offset_for_light_one.1;
        }

        // Check if light_two and light_three can be placed accordingly
        if let Some(&(x2, y2)) = cloned_grid.get(&2) {
            if (x2, y2) != light_two {
                continue;
            }
        }
        if let Some(&(x3, y3)) = cloned_grid.get(&3) {
            if (x3, y3) != light_three {
                continue;
            }
        }
        // If we reach here, it means all lights can be placed accordingly
        // Return the position of light 2026, as per the problem statement
        if let Some(&(x2026, y2026)) = cloned_grid.get(&2026) {
            return format!("{x2026},{y2026}");
        }
    }

    panic!("No valid placement found for light 2026")
}

#[derive(Debug)]
enum ParseError {
    InvalidLine,
    InvalidNumber,
}

fn parse_input(input: &str) -> Result<HashMap<u16, HashSet<u16>>, ParseError> {
    let lines = input
        .lines()
        .map(|l| l.split('-'))
        .map(|mut s| {
            let id = s
                .next()
                .ok_or(ParseError::InvalidLine)?
                .parse::<u16>()
                .map_err(|_| ParseError::InvalidNumber)?;
            let connected_ids = s
                .next()
                .ok_or(ParseError::InvalidLine)?
                .split(',')
                .map(|n| n.parse::<u16>().map_err(|_| ParseError::InvalidNumber))
                .collect::<Result<HashSet<u16>, ParseError>>()?;
            Ok((id, connected_ids))
        })
        .collect::<Result<Vec<(u16, HashSet<u16>)>, ParseError>>()?;

    // Input contains **partial** list of connections between nodes
    // We should build both ways
    let mut nodes = HashMap::new();

    for (id, connected_ids) in lines {
        nodes
            .entry(id)
            .or_insert_with(HashSet::new)
            .extend(&connected_ids);
        for &connected_id in &connected_ids {
            nodes
                .entry(connected_id)
                .or_insert_with(HashSet::new)
                .insert(id);
        }
    }
    Ok(nodes)
}

fn distance_between_nodes(
    neighbours: &HashMap<u16, HashSet<u16>>,
    start: u16,
    end: u16,
) -> Option<u16> {
    let mut traversal_queue = VecDeque::from([(start, 0)]);
    let mut visited = HashSet::new();

    while let Some((current, length)) = traversal_queue.pop_front() {
        if current == end {
            return Some(length);
        }

        if let Some(neighbors) = neighbours.get(&current) {
            if visited.insert(current) {
                traversal_queue.extend(neighbors.iter().map(|&n| (n, length + 1)));
            }
        }
    }

    None
}

fn build_grid(neighbours: &HashMap<u16, HashSet<u16>>) -> HashMap<u16, (i32, i32)> {
    // Find four corners based on number of connections (2)
    let corners = neighbours
        .iter()
        .filter(|(_, connected)| connected.len() == 2)
        .map(|(&id, _)| id)
        .collect::<Vec<u16>>();

    // Pick the two adjacent corners as locators for the grid
    let a = corners[0];
    let (b, edge_length) = corners
        .iter()
        .copied()
        .filter(|&corner| corner != a)
        .map(|corner| {
            let distance =
                distance_between_nodes(neighbours, a, corner).expect("Corners should be connected");
            (corner, i32::from(distance))
        })
        .min_by_key(|&(_, distance)| distance)
        .expect("Expected another corner");

    // Build out grid using the two corners as reference points.
    // Iteratively place nodes based on their distances to the corners.
    // 1 from top-left and edge - 1 from bottom-left means below the top-left corner.

    let mut grid = HashMap::new();
    for &node in neighbours.keys() {
        let distance_to_a = i32::from(distance_between_nodes(neighbours, a, node).unwrap());
        let distance_to_b = i32::from(distance_between_nodes(neighbours, b, node).unwrap());

        // Arbitrarily decide that a is the top-left corner of the grid, and b is the top-right corner.
        let x = (distance_to_a - distance_to_b + edge_length) / 2;
        let y = distance_to_a - x;

        grid.insert(node, (x, y));
    }

    grid
}
