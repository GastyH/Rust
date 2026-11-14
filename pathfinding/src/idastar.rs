extern crate piston_window;

use crate::*;
use std::cmp::Ordering;

#[derive(PartialEq, Clone, Copy)]
struct NodeInfo {
    distance: u32,
    heuristic: u32,
}

impl PartialOrd for NodeInfo {
    fn partial_cmp(&self, other: &NodeInfo) -> Option<Ordering> {
        let self_is_max = self.distance == u32::MAX || self.heuristic == u32::MAX;
        let other_is_max = other.distance == u32::MAX || other.heuristic == u32::MAX;
        if self_is_max && other_is_max {
            return Some(Ordering::Equal);
        }
        if self_is_max {
            return Some(Ordering::Greater);
        }
        if other_is_max {
            return Some(Ordering::Less);
        }
        (self.distance + self.heuristic).partial_cmp(&(other.distance + other.heuristic))
    }
}

impl From<(u32, u32)> for NodeInfo {
    fn from(tuple: (u32, u32)) -> Self {
        NodeInfo { distance: tuple.0, heuristic: tuple.1 }
    }
}

pub struct IDAStar<'a> {
    start: usize,
    finish: usize,
    maze: &'a Vec<Node>,
    
    solution: Vec<usize>,
    node_infos: Vec<NodeInfo>,
    visited: Vec<usize>,
}

impl IDAStar<'_> {
    fn draw_current_state(&mut self, context: &Context, g: &mut G2d, is_solved: bool) {
        if is_solved {
            if self.node_infos[self.finish].distance != u32::MAX {
                //if there is indeed a solution
                draw_path(context, g, &self.solution);
                
                draw_node_indicator(context, g, self.start, [0.0, 0.0, 1.0, 1.0]);
                draw_node_indicator(context, g, self.finish, [0.0, 0.0, 1.0, 1.0]);
            }
        } else {            
            draw_path(context, g, &self.solution);
            
            draw_node_indicator(context, g, self.start, [0.0, 0.0, 1.0, 1.0]);
            draw_node_indicator(context, g, self.finish, [0.0, 0.0, 1.0, 1.0]);
            //draw_node_indicator(context, g, self.stack.last(), [1.0, 0.5, 0.0, 1.0]);
        }
    }

    fn search_iter(previous_cost: u32, &mut current_cost: u32) -> Some(bool) {
        if let Some(current_node) = self.solution.last() {
            if current_node == self.finish {
                return Some(true);
            }
            let new_cost = previous_cost + self.node_infos[current_node].heuristic
            if new_cost > current_cost {
                current_cost = new_cost;
                return None;
            }
            let min_cost = u32::MAX;
            for dir in self.maze[current_node].neighbours.iter() {
                let neightbour_index = get_array_val_from_val_and_dir(current_node, dir)
                if self.solution.iter().find(neightbour_index).is_some() {
                    continue;
                }
                self.solution.push(neightbour_index);
                let copy_cost = current_cost;
                match search_iter(previous_cost + 1, copy_cost) {
                    Some(e) => return Some(e),
                    None => {
                        if copy_cost < min_cost {
                            min_cost = copy_cost;
                        }
                    }
                }
                self.solution.pop();
            }

        } else {
            return Some(false);
        }
    }
}

impl<'a> CreateAlgo<'a> for IDAStar<'a> {
    fn new(maze: &'a Vec<Node>, start: usize, finish: usize) -> IDAStar<'_> {
        let mut idastar = IDAStar { maze, start, finish, solution: vec![start], node_infos: Vec::with_capacity(SIZE as usize), visited: Vec::new() };
        let (mut fx, mut fy) = (0, 0);
        get_coord_vals(finish, &mut fx, &mut fy);
        for i in 0..SIZE {            
            let (mut x, mut y) = (0, 0); 
            get_coord_vals(i as usize, &mut x, &mut y);
            idastar.node_infos.push((u32::MAX, ((x - fx).abs() + (y - fy).abs()) as u32, usize::MAX).into());
        }
        idastar.node_infos[start].distance = 0;
        idastar.current_cost = idastar.node_infos[start].heuristic;
        idastar
    }
}

impl SearchAlgo for IDAStar<'_> {
    fn solve(&mut self) -> Option<Vec<usize>> {
        let cost = self.node_infos[self.start].heuristic;
        loop {
            if let Some(sol) = self.search_iter(0, cost) {
                if sol {
                    return Some(self.solution.clone());
                } else {
                    return None;
                }
            }
            if cost == u32::MAX { return None; }
        }
    }

    fn control_solve(&mut self, window: &mut PistonWindow) {
        let mut is_solved = false;
        while let Some(e) = window.next() {
            window.draw_2d(&e, |c, g, _| {                            
                clear([1.0, 1.0, 1.0, 1.0], g);
                draw_labyrinth(&c, g, self.maze);
                self.draw_current_state(&c, g, is_solved);
            });

            if let Some(button) = e.press_args() {
                if button == Button::Mouse(MouseButton::Left) {
                    if is_solved {
                        break;
                    } else {
                        if let Some(r) = self.iter_solve(){
                            let (mut a, mut b, mut c, mut d) = (0, 0, 0, 0);
                            get_coord_vals(self.start, &mut a, &mut b);
                            get_coord_vals(self.finish, &mut c, &mut d);
                            if r {
                                println!("Success from [{}, {}] to [{}, {}]", a, b, c, d);
                            } else {
                                println!("Failure from [{}, {}] to [{}, {}]", a, b, c, d);
                            }
                            is_solved = true;
                        };
                    }
                } 
                else if button == Button::Mouse(MouseButton::Right) {
                    break;
                }
            }
        }
    }

    fn iter_solve(&mut self) -> Option<bool> {

        let mut min_cost = u32::MAX;

        while let Some(current_node) = self.solution.last() {
            if current_node == self.finish {
                return Some(true);
            }

            let new_cost = current_cost + self.node_infos[current_node].heuristic;
            if new_cost > current_cost {
                current_cost = new_cost;
            }

            for dir in self.maze[current_node].neighbours.iter() {
                let neightbour_index = get_array_val_from_val_and_dir(current_node, dir)
                solution.push(neightbour_index);
            }
        }

        Some(false)
    }
}
