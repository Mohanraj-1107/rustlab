fn main(){
    let a=10; 
    let b=20;
    let sum=add_num(&a,&b); // pass the reference , & used to pass the reference of the variable
                    // here we only pass the reference , not ownership so we can access the variables after the function call
    println!("a {}",a);
    println!("b {}",b);
    println!("sum {}",sum);
}

fn add_num(a:&isize,b:&isize)->isize{ 
    let sum=a+b;
    return sum;
}