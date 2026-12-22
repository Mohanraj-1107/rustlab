fn main() {
    println!("Hello, world!");
    let a=10;
    let b=10;
    get_num(a);
    get_num(b);
    // println("Number a : {}",a); // it will throw error beacause the ownership handovered to get_num() function
    // println("Number a : {}",b);
}

fn get_num(num:usize){
    println!("num {}",num); // drop function will called here , the num not available after this scope 
}