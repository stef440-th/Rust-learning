use std::fmt;

#[derive(Debug)]

struct Matrix(f32, f32, f32, f32);

impl fmt::Display for Matrix{
    fn fmt(&self, f: &mut fmt::Formatter)-> fmt::Result{
        write!(f,"{}, {}, {}, {}", self.0, self.1, self.2, self.3)
    }
}
fn main(){
        let matrice= Matrix(1.4, 1.5, 1.6, 2.4);
        println!("{:?}", matrice);
}
