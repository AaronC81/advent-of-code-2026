use std::str::FromStr;

use crate::aoc::Part;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum WaypointColour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl FromStr for WaypointColour {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "r" => Ok(WaypointColour::Red),
            "o" => Ok(WaypointColour::Orange),
            "y" => Ok(WaypointColour::Yellow),
            "g" => Ok(WaypointColour::Green),
            "b" => Ok(WaypointColour::Blue),
            "v" => Ok(WaypointColour::Violet),
            _ => Err(format!("unknown colour {s}")),
        }
    }
}

impl WaypointColour {
    const COUNT: u32 = 6;

    fn order_index(self: WaypointColour) -> u32 {
        match self {
            WaypointColour::Red => 0,
            WaypointColour::Orange => 1,
            WaypointColour::Yellow => 2,
            WaypointColour::Green => 3,
            WaypointColour::Blue => 4,
            WaypointColour::Violet => 5,
        }
    }

    fn distance_to_next(self: WaypointColour, other: WaypointColour) -> u32 {
        let self_index = self.order_index();
        let other_index = other.order_index();

        if self_index == other_index {
            // Need to find the NEXT one
            return Self::COUNT;
        }

        if other_index > self_index {
            // No wrap required, just move forward
            return other_index - self_index;
        }

        // Need to wrap
        let distance_to_wrap = Self::COUNT - self_index;
        distance_to_wrap + other_index
    }
}

struct Robot {
    pub current_waypoint_colour: WaypointColour,
    pub distance_travelled: u32,
}

impl Robot {
    fn new() -> Self {
        Self {
            current_waypoint_colour: WaypointColour::Red,
            distance_travelled: 0,
        }
    }

    fn move_to(&mut self, colour: WaypointColour) {
        let distance = self.current_waypoint_colour.distance_to_next(colour);
        
        self.current_waypoint_colour = colour;
        self.distance_travelled += distance;
    }
}

pub fn day_2(input: &str, part: Part) -> Result<String, String> {
    match part {
        Part::PartOne => {
            let mut robot = Robot::new();
        
            let waypoints: Vec<WaypointColour> = input
                .chars()
                .map(|c| c.to_string().parse())
                .collect::<Result<_, _>>()?;
        
            for waypoint in waypoints {
                robot.move_to(waypoint);
            }
        
            Ok(robot.distance_travelled.to_string())
        }

        Part::PartTwo => {
            todo!()
        }
    }
}
