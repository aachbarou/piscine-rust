 use std::io;
fn  main(){
    let mut trial : i32 = 1 ;
    loop {
    println!("I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?");
    let  answer = "The letter e\n";
    let   mut guess = String::new();
    io::stdin().read_line( &mut guess).expect("Error");
    if  guess == answer {
        println!("Number of trials: {trial}");
        break
    }
    trial += 1 
    }
   
}