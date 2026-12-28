struct Student {
    name: String,
    age: u32,
}

impl Student {
    fn display(&self) {
        println!("Name: {}", self.name);
        println!("Age: {}", self.age);
    }
}

fn main() {
    let student1 = Student {
        name: String::from("Souparnika"),
        age: 24,
    };
    student1.display();
}