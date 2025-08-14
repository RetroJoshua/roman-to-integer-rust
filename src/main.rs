use std::io::{self, Read};
use std::env;
struct Solution;

impl Solution{
	pub fn roman_to_int(s:String)->i32{
		let mut result = 0;
		let chars: Vec<char> = s.chars().collect();
		
		for i in 0..chars.len(){
			let current_value = Self::get_value(chars[i]);
			
			//check if we need to substract 
			if i + 1 < chars.len() && current_value < Self::get_value(chars[i+1]){
				result -= current_value;
			}else{
				result+=current_value;
			}
		}
		result
	}
	
	fn get_value(c: char)->i32{
		match c {
			'I' => 1,
			'V' => 5,
			'X' => 10,
			'L'=> 50,
			'C' => 100,
			'D' => 500,
			'M' => 1000,
			_ => 0,
		}
	}
}

fn main(){
	let s = env::args().nth(1).expect("Provide a Roman numeral");
	//let mut input = String::new();
	//io::stdin().read_to_string(&mut input).unwrap();
	//let s = input.trim().to_string();
	let val = Solution::roman_to_int(s);
	println!("{val}");
}
