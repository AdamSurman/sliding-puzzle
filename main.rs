extern crate rand;

use rand::Rng;
use std::collections::VecDeque;
use std::collections::HashSet;

pub enum Direction {
	Up,
	Down,
	Left,
	Right,
}

pub struct Point {
	x: usize,
	y: usize,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Matrix {
	side: usize,
	data: Vec<u8>,
}

impl Matrix {
	pub fn new(size: usize) -> Self {
		if size > 16 {
			return Self {side: 0, data: vec![0; 0]};
		}
		return Self {side: size, data: vec![0; size * size]};
	}

	pub fn populate(mut self) -> Self {
		for i in 1..(self.side * self.side) {
			let mut n = rand::thread_rng().gen::<usize>() % (self.side * self.side);
			while self.data[n] != 0 {
				n = n + 1;
				if n >= 9 {
					n = 0;
				}
			}
			self.data[n] = i as u8;
		}
		return self;
	}

	pub fn print(&self) {
		for i in 0..self.side {
			print!("[");
			for j in 0..self.side {
				print!(" {:^3} ", self.data[i * self.side + j]);
				if j != self.side - 1 {
					print!("|");
				}
			}
			println!("]");
		}
	}

	pub fn swap(&self, x: usize, y: usize, direction: Direction) -> Self {
		let mut next = self.clone();
		if x < next.side && y < next.side {
			let prev: *mut u8 = &mut next.data[y * next.side + x] as *mut u8;
			let next: *mut u8 = match direction {
				Direction::Up if y != 0 =>
					&mut next.data[(y - 1) * next.side + x] as *mut u8,
				Direction::Down if y != next.side - 1 =>
					&mut next.data[(y + 1) * next.side + x] as *mut u8,
				Direction::Left if x != 0 =>
					&mut next.data[y * next.side + x - 1] as *mut u8,
				Direction::Right if x != next.side - 1 =>
					&mut next.data[y * next.side + x + 1] as *mut u8,
				_ => prev,
			};
			unsafe { // isnt actually unsafe because neither $prev nor $next can be null
				let temp = *prev;
				*prev = *next;
				*next = temp;
			}
		}
		return next;
	}

	pub fn get_zero_pos(&self) -> Point {
		for y in 0..self.side {
			for x in 0..self.side {
				if self.data[y * self.side + x] == 0 {
					return Point {x, y};
				}
			}
		}
		return Point {x: 0, y: 0};
	}
}

fn width_solve(input: &Matrix, model: &Matrix) -> i32 {
	let mut queue = VecDeque::new();
	let mut existing = HashSet::new();
	queue.push_back((input.clone(), 0i32));
	existing.insert(input.clone());
	loop {
		if  queue.is_empty() {
			return -1;
		}
		let current = queue.pop_front().unwrap();
		if current.0 == *model {
			return current.1;
		}
		let zero_pos = current.0.get_zero_pos();
		for direction in [Direction::Up, Direction::Down, Direction::Left, Direction::Right] {
			let next = current.0.swap(zero_pos.x, zero_pos.y, direction);
			if next == current.0 {
				continue;
			}
			if existing.contains(&next) {
				continue;
			}
			next.print();
			println!();
			queue.push_back((next.clone(), current.1 + 1));
			existing.insert(next);
		}	
	}
}

fn main() {
	let m1 = Matrix::new(3).populate();

	m1.print();
	println!();

	let model = Matrix {side: 3, data: (0..9).collect()};

	let num = width_solve(&m1, &model);
	println!("Puzzle can be solved in {num} moves");
	m1.print();
}
