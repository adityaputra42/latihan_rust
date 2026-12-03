fn main() {
    let numbers = [12, 16, 8, 3];
    println!("numbers: {:?}, len: {}", numbers, numbers.len());
    println!("numbers[0]: {:?}", numbers[0]);
    println!("numbers[1]: {:?}", numbers[1]);

    let slice_a = &numbers[1..4];
    println!("slice_a: {:?}, len: {}", slice_a, slice_a.len());
    println!("slice_a[0]: {:?}", slice_a[0]);
    println!("slice_a[1]: {:?}", slice_a[1]);

    let slice_b = &slice_a[1..=2];
    println!("slice_b: {:?}, len: {}", slice_b, slice_b.len());
    println!("slice_b[0]: {:?}", slice_b[0]);
    println!("slice_b[1]: {:?}", slice_b[1]);
}

#[test]
fn tuple() {
    let data: (i32, f64, bool) = (10, 6.5, true);
    println!("{:?}", data);

    let (a, b, _) = data;

    println!("{} {}", a, b);
}

#[test]
fn vector() {
    let mut data_one = vec!["batman", "superman", "lobo"];
    println!("data: {:?}", data_one);
    println!(
        "length: {}, capacity: {}",
        data_one.len(),
        data_one.capacity()
    );

    data_one.pop();
    println!("data: {:?}", data_one);
    println!(
        "length: {}, capacity: {}",
        data_one.len(),
        data_one.capacity()
    );

    data_one.remove(1);
    println!("data: {:?}", data_one);
    println!(
        "length: {}, capacity: {}",
        data_one.len(),
        data_one.capacity()
    );

    data_one.push("constantine");
    data_one.push("trigon");
    data_one.push("darkseid");
    println!("data: {:?}", data_one);
    println!(
        "length: {}, capacity: {}",
        data_one.len(),
        data_one.capacity()
    );
}

#[test]
fn vector_append() {
    let mut result_one = vec![3, 1, 2];
    result_one.append(&mut vec![4, 5]);
    println!("data: {:?}", result_one);
    println!(
        "length: {}, capacity: {}",
        result_one.len(),
        result_one.capacity()
    );
}

#[test]
fn vector_ownership() {
    let vec_ten = vec![1, 2, 3];
    for e in &vec_ten {
        print!("{e} ");
    }
    for i in 0..vec_ten.len() {
        print!("{} ", vec_ten[i]);
    }
}
