use std::collections::BTreeMap;
use std::fs;


fn main() {
    let input = fs::read_to_string("input").unwrap();
    let mut connections = BTreeMap::new();
    for line in input.lines() {
        let (source, destinations) = line.split_once('-').unwrap();
        let source : u32 = source.parse().unwrap();
        for dest in destinations.split(',') {
            let dest : u32 = dest.parse().unwrap();
            let entry = connections.entry(source).or_insert(Vec::new());
            entry.push(dest);
            let entry = connections.entry(dest).or_insert(Vec::new());
            entry.push(source);
        }
    }
    let dimension = connections.len().isqrt();
    let middle = dimension / 2;

    let (corner, corner_conn) = connections.iter().find(|(_, conn)| conn.len() == 2).unwrap();

    //first row
    let mut current_point = corner_conn[0];
    let mut current_row = Vec::new();
    current_row.push(*corner);
    current_row.push(current_point);
    for i in 2..dimension {
        let next_point = connections[&current_point]
            .iter()
            .find(|p| !current_row.contains(p) && connections[&p].len() < 4)
            .unwrap();
        current_row.push(*next_point);
        current_point = *next_point;
    }

    //next rows
    let mut last_row = current_row;
    let mut current_row : Vec<u32> = Vec::new();
    let mut second_last_row : Vec<u32> = Vec::new();

    let (mut a, mut b, mut c, mut target) = (None, None, None, None);

    for row_num in 1..dimension {
        for i in 0..dimension {
            let point = *connections[&last_row[i]]
                .iter()
                .find(|p| !current_row.contains(p)
                    && !last_row.contains(p)
                    && !second_last_row.contains(p)
                    && connections[p].iter().all(|c| *c == last_row[i] || !last_row.contains(c)))
                .unwrap();
            if point == 1 {
                a = Some((row_num, i));
            }
            if point == 2 {
                b = Some((row_num, i));
            }
            if point == 3 {
                c = Some((row_num, i));
            }
            if point == 2026 {
                target = Some((row_num, i));
            }
            if a.is_some() && b.is_some() && c.is_some() && target.is_some() {
                break;
            }
            current_row.push(point);
        }
        if a.is_some() && b.is_some() && c.is_some() && target.is_some() {
            break;
        }
        second_last_row = last_row;
        last_row = current_row;
        current_row = Vec::new();
    }

    let (a_x, a_y) = a.unwrap();
    let (b_x, b_y) = b.unwrap();
    let (c_x, c_y) = c.unwrap();
    let (target_x, target_y) = target.unwrap();

    println!("1: {a_x}, {a_y}");
    println!("2: {b_x}, {b_y}");
    println!("3: {c_x}, {c_y}");
    println!("2026: {target_x}, {target_y}");
}
