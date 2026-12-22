fn main(){
    case1();
    case2();
    case3();
    case4();
}

fn checking(a:&mut isize,b:&mut isize){
    let sum=*a+*b; // dereferencing to accessing the value
    println!("The sum and and b is {}",sum);
}

fn case1(){

    let mut a=10; 
    let mut b=20; 
    println!("The value of a={} and b={}",a,b);
    checking(&mut a,&mut b);
    let r1=&mut a;
    // let r2=&mut a;
    println!("{}", r1);
    // println!("{}", r2); // can't create multiple mutable references at a time.

}

fn case2(){ // we can create multiple immutable references for a variable , because it only allows read
    let mut a=10;
    let mut b=20;

    let r1=&a; // multiple mutable references
    let r2=&b;
    let r3=&a;

    println!("Value of r1 is {}",r1);
    println!("Value of r2 is {}",r2);
    println!("Value of r3 is {}",r3);
}

fn case3(){ // we can't mix the mutable and immutable reference in same place , if we use it will throws error
    let mut a=10;  // Because mutable referenc may modify the value , but those changes are not visible to the immutable references 
    let mut b=20; 

    let r1=&mut a;
    let r2=&mut b;
    // let r3=a;
    // let r4=b;

    // println!("references {} {} {} {} ",r1,r2,r3,r4);
}

fn case4(){ // we can create multiple mutable scopes with scope separation
    let mut a=10;
    let mut b=20;
    {
        let r1=&mut a;
        println!("the value of a is {}",r1);
    }
    {
        let r2=&mut a;
        println!("the value of a is {}",r2);
    }
    let r3=&a; // now we can create the immutable refrences because the mutable references droped before this line
    println!("the value of the a is {}",r3);
}