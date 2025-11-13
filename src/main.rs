
trait ShowInfo {
    fn show_info(&self);
}


struct BaseStudentInfo {
    name: String,
    gpa: f32,
    major: String,
}


struct UndergradStudent {
    info: BaseStudentInfo,
}


struct GradStudent {
    info: BaseStudentInfo,
    thesis_title: String,
}
impl ShowInfo for UndergradStudent {
    fn show_info(&self) {
        println!(
            "Undergrad: {}, GPA: {}, Major: {}",
            self.info.name, self.info.gpa, self.info.major
        );
    }
}


impl ShowInfo for GradStudent {
    fn show_info(&self) {
        println!(
            "Grad: {}, GPA: {}, Major: {}, Thesis: {}",
            self.info.name, self.info.gpa, self.info.major, self.thesis_title
        );
    }
}


struct Enrollment {
    students: Vec<Box<dyn ShowInfo>>,
}

impl Enrollment {
    fn new() -> Self {
        Enrollment {
            students: Vec::new(),
        }
    }


    fn enroll<T>(&mut self, student: T)
    where
        T: ShowInfo + 'static,
    {
        self.students.push(Box::new(student));
    }

    fn show_all(&self) {
        for s in self.students.iter() {
            s.show_info();
        }
    }
}

fn main() {

    let u1 = UndergradStudent {
        info: BaseStudentInfo {
            name: "Troy".to_string(),
            gpa: 3.5,
            major: "Computer Science".to_string(),
        },
    };

    let u2 = UndergradStudent {
        info: BaseStudentInfo {
            name: "Ma".to_string(),
            gpa: 3.2,
            major: "Mathematics".to_string(),
        },
    };

    let g1 = GradStudent {
        info: BaseStudentInfo {
            name: "Nurbekov".to_string(),
            gpa: 3.9,
            major: "Data Science".to_string(),
        },
        thesis_title: "Rust for Systems".to_string(),
    };

    let g2 = GradStudent {
        info: BaseStudentInfo {
            name: "Dave".to_string(),
            gpa: 3.8,
            major: "AI & ML".to_string(),
        },
        thesis_title: "Trait Based Design in Rust".to_string(),
    };


    let mut enrollment = Enrollment::new();
    enrollment.enroll(u1);
    enrollment.enroll(u2);
    enrollment.enroll(g1);
    enrollment.enroll(g2);


    enrollment.show_all();
}
