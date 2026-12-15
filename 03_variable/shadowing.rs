fn main(){
    let x = 5; // tipe data integer
    let x = x + 1; // shadowing, tipe data integer
    let x = x * 2; // shadowing, tipe data integer
    println!("Nilai x: {}", x);
}