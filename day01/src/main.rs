use std::collections::HashMap;
use std::fs;


fn main() {
    let input = fs::read_to_string("input").unwrap();
    let mut counter = HashMap::new();
    let (mut first, mut second, mut third) = (None, None, None);
    let (mut first_cnt, mut second_cnt, mut third_cnt) = (0, 0, 0);
    for num in input.lines() {
        let num : u32 = num.parse().unwrap();
        let count = counter.entry(num).or_insert(0);
        *count += 1;
    }
    for (num, count) in counter {
        if first == None {
            first = Some(num);
            first_cnt = count;
            continue;
        }
        if count < first_cnt {
            third = second;
            third_cnt = second_cnt;
            second = first;
            second_cnt = first_cnt;
            first = Some(num);
            first_cnt = count;
            continue;
        }
        if second == None {
            second = Some(num);
            second_cnt = count;
            continue;
        }
        if count < second_cnt {
            third = second;
            third_cnt = second_cnt;
            second = Some(num);
            second_cnt = count;
            continue;
        }
        if third == None {
            third = Some(num);
            third_cnt = count;
            continue;
        }
        if count < third_cnt {
            third = Some(num);
            third_cnt = count;
            continue;
        }

    }
    println!("{first:?}, {second:?}, {third:?}");
    if let (Some(first), Some(second), Some(third)) = (first, second, third) {
        println!("{}", first*second*third);
    }
}
