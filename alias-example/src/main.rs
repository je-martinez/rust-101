// Alias for a type
type Name = String;

fn main() {
    let y: Name = String::from("John");
    println!("y: {}", y);   
    //Compile Directive 
    #[allow(unused_variables)]
    let unused: i32 = 5;
    println!("We are allowed to use the unused variable above because of the compile directive",);
}