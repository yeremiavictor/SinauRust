fn main(){
    // tuple adalah tipe data compound yang dapat menyimpan beberapa tipe data sekaligus
    let person: (&str, i32, bool) = ("Andi", 25, true);
    println!("Nama: {}, Umur:{}, Aktif:{}", person.0, person.1, person.2);

    //array adalah tipe data compound yang dapat menyimpan beberapa nilai dengan tipe data yang sama
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];
    println!("Angka pertama: {}", numbers[0]);
}