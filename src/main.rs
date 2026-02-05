use std::io;

/*fn main() {
    println!("Enter a number");
    let mut num = String::new();
    io::stdin().read_line(&mut num).expect("Could not read input");

    let num = num.trim();

    if !num.chars().all(|c| c.is_ascii_digit()){
        println!("The number should be only digits");
    } else {
        let n:i32 = num.parse().expect("Enter number only");
        let ans = fib(n);
        println!("The digit at {} place is {}",n,ans);
    }
}

//speed fomula for fibonacci sum = (1/5.sqrt())*(((1+5.sqrt())/2)-(1-5.sqrt())/2)

pub fn fib(n: i32) -> i32{
    if n < 2{
        n
    } else{
        fib(n - 2) + fib(n - 1)
    }
    
} */

//Using loop 

fn main(){

    println!("Enter a number");

    let mut num = String::new();
    io::stdin().read_line(&mut num).expect("Could not read input");
    let num = num.trim();

    if !num.chars().all(|c| c.is_ascii_digit()){
        println!("The number should be only digits");
        return;
    } 

    let n : i32 = num.trim().parse().expect("Enter a number");
    
    let mut a = 1;
    let mut b = 1;

    for i in 0..n as usize{
        println!("{a}");
        let next = a + b;
        a = b;
        b = next;
    }

}
