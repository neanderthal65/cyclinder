// This script will calculate the volume of a cylinder
// Volume = π * r^2 * h

fn calculate_volume(radius: f64, height: f64) -> f64 {
    let pi = std::f64::consts::PI;
    pi * radius.powi(2) * height
}

fn main() {
    println!("*****************Cyclinder Calculator**************");
    println!("Enter the radius of the cylinder:");
    let mut radius_input = String::new();
    std::io::stdin()
        .read_line(&mut radius_input)
        .expect("Failed to read line");
    let radius: f64 = radius_input.trim().parse().expect("Please enter a valid number");
    println!("Enter the height of the cylinder:");
    let mut height_input = String::new();
    std::io::stdin()
        .read_line(&mut height_input)
        .expect("Failed to read line");
    let height: f64 = height_input.trim().parse().expect("Please enter a valid number");
    let volume = calculate_volume(radius, height);
    println!("The volume of the cylinder is: {}", volume);  
}
