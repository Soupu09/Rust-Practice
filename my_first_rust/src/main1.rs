struct Student {

    name: String,
    age: u32,
    marks: f64,
    grade: char,

}

fn main() {

    let student1 = Student {

        name: String::from("Souparnika"),
        age: 24,
        marks: 85.5,
        grade: 'A',

    };

    println!("Name: {}", student1.name);
    println!("Age: {}", student1.age);
    println!("Marks: {}", student1.marks);
    println!("Grade: {}", student1.grade);

}