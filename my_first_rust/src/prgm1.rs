struct Student {
    name: String,
    marks: f64,
}

fn main() {

    let mut student1 = Student {

        name: String::from("Souparnika"),
        marks: 75.0,

    };

    student1.marks = 90.0;

    println!("Name: {}", student1.name);
    println!("Updated Marks: {}", student1.marks);

}