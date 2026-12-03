fn main() {
    let res3 = calculate_box_volume3(20, 10, 5);
    let message3 = format!("the box volume is {}", res3);
    greet_custom_message("Damian", message3.as_str());

    println!("{}", get_score_message(100.0));
    println!("{}", get_score_message(98.2));
    println!("{}", get_score_message(33.12));

    println!("enter a message:");
    let mut message = std::string::String::new();
    let stdin_reader = std::io::stdin();
    let reader_res = stdin_reader.read_line(&mut message);
    if reader_res.is_err() {
        println!("error! {:?}", reader_res.err());
        return;
    }
    println!("message: {}", message);
}
fn get_score_message(score: f32) -> &'static str {
    if score == 100.0 {
        return "you got a perfect score!";
    }
    if score > 76.0 {
        return "congrats, you passed the exam!";
    }
    "your score is below the passing grade"
}

fn calculate_box_volume3(width: i32, height: i32, length: i32) -> i32 {
    width * height * length
}
fn greet_custom_message(name: &str, message: &str) {
    println!("hi {name}, {message}");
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
