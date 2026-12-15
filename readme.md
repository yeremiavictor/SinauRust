# Sinau Rust

## Cek Versi Rust

Mengingat betapa viralnya bahasa pemrograman ini maka saya akan mencoba untuk mengulik bagaimana cara menggunakan bahasa ini. walaupun proses intalasinya lebih ribet dengan resource yang cukup besar. Namun efisiensi dari bahasa ini patut dicoba dan dipelajari.

Kamu bisa compile rust dengan cara instalasi / menjalankan rust via web:
https://play.rust-lang.org/

Cek Versi RUST yang telah terinstall dalam komputer Anda.

```shell
rustc --version
cargo --version
```

cek jalankan rust bisa menggunakan rustc dan cargo
untuk rustc:

```shell
rustc nama_project.rs
./nama_project
```

untuk menggunakan cargo:

```shell
cargo new nama_project
cd nama_project
cargo run
```

## Tipe data

Rust adalah bahasa yang staticaly typed, mirip seperti ketika kamu belajar ngoding menggunakan C / Pascal yang artinya semua tipe data harus di definisikan di awal saat kamu compile. Selain itu Rust juga punya fitur (type inference) yang membuat kami tidak perlu menulis kan tipe secara eksplisit (mendekati python)

Nah di RUST secara default ada 2 tipe data:

1. Scalar Types
   Scalar adalah tipe data yang bernilai tunggal. Secara default Rust punya 4 tipe data:
   1. Integer
      Penulisan angka bulat menggunakan format isize contoh:
      i8, i16, i32, i64, i128 dan seterusnya.
      sedangkan pada u8, u16, u32, u64, u128, u256 dan seterusnya.

   ```rust
        let x: i32 = -42;
        let y: u128 = 100;
   ```

   2. Floating Point
      Angka desimal bisa di isi dengan presisi dengan 2 buah tipe data saja f32 atau f64

   ```rust
        let phi:f64 = 3.14;
   ```

   3. Boolean
      nilai logika bisa di isi dengan <b>true</b> dan <b>false</b>

   ```rust
       let is_active: bool = true;
   ```

   4. Character
      karakter digunakan untuk unicode tunggal dengan menambahkan tanda kutip tunggal ( ' )

   ```rust
        let letter: char ='A'
        let emoji: char = '😂'
   ```

2. Compound Types
   1. Tuple
      Bisa menyimpan berbagai tipe data dalam satu variabel.

      ```rust
        let person: (&str, 132, bool) = ("Andi", 25, true);
        println!("Nama: {}, Umur:{}, Aktif:{}", person.0, person.1, person.2);
      ```

   2. Array
      Koleksi data dengan tipe sama dan ukuran yang tetap.
      ```rust
        let numbers: [i32; 5] = [1, 2, 3, 4, 5];
        println!("Angka pertama: {}", numbers[0]);
      ```

3. Inference
   Rust juga dapat menebak tipe data secara otomatis seperti ini.

   ```rust
    let a = 1;
    let b = "Nama Kamu";

    println!("a: {}", a);
    println!("b: {}", b);
    println!("Kamu dapat no.{} lho {}",a,b)
   ```

4. Rust juga bisa dipakai untuk casting tipe data
   untuk rumusnya bisa menggunakan as.
   ```rust
   let x: i32 = 10;
   let y: f64 = x as f64;
   ```

### Variabel

Variabel adalah tempat untuk menyimpan nilai yang bisa disimpan dalam program. dalam RUST variabel di definisikan dalam 'let'.

1. Immutable Variable
   Immutable Variable adalah variabel yang didesain untuk tidak dapat di rubah selesai kamu inisialisasi. kalau dipaksa untuk dirubah maka akan terjadi error.

   ```rust
       let x = 10;
       // kalau menjalankan ini pasti error
       // x = 20;  pasti error
   ```

2. Mutable Variable
   Mutable variable adalah variabel yang didesain untuk dapat melakukan pembaruan.

   ```rust
       let mut counter = 0;
       counter = counter + 1;
       println("Counter:{}", counter);
   ```

3. Constant
   Rust memliki variabel konstanta seperti dengan pemrograman lainnya, tapi const harus ditentukan saat compile time dan tidak bisa diubah. secara umum menggunakan KAPITAL

   ```rust
       const POIN: u32=100;
       fn main(){
           println!("Max: {}",POIN)
       }
   ```

4. Shadowing
   Rust juga mendukung shadowing atau mendefinisikan ulang variabel dengan nama yang sama, variabel lama hanya akan tertutup dengan variabel baru.

   ```rust
       let x = 5; // tipe data integer
       let x = x + 1; // shadowing, tipe data integer
       let x = x * 2; // shadowing, tipe data integer
       println!("Nilai x: {}", x);
   ```

   Perbedaan antara shadowing dan mut, kalau mut benar benar mengubah nilai variabel yang sama, sedangkan shadowing membuat variabel baru dengan nama yang sama.
