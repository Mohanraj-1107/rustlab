fn main(){
    string();
}

fn string(){
    let str=String::from("hello");

    //shallow and deep clone 
    //shallow clone -> only stores the reference of the already available variable
    //deep clone --> Allocate new memory space in heap and copies the value
    // let strcopy=str;  
    // println!("{}",str);// error -->  because ownership transfers to strcopy , str is dropped immediately

    //shallow copy
    let shallowStr=&str; // it only stores the reference of the "hello" that present in heap memory
    println!("{}",str);
    println!("{}",shallowStr);

    //Deep copy
    let deepStr=str.clone(); // allocate new memory space in heap and copies the "hello" into it. (expensive operation)
    println!("{}",deepStr);
}

//stack --> can hold scalar types
//heap --> stores the dynamically allocated values

// shallow and deep only applicable for the values that are available in heap memory
// for int , char , bool scalar types always copies the actual values