//! Built-in section grouping ranges for Technical Data (petrol/diesel) and Wheel Alignment
//! `ITEM` IDs (`ENG/SCRIPT.IDF` supplies all field labels and units directly).

pub const PETROL_GROUP_ORDER: &[&str] = &[
    "Vehicle identification",
    "Ignition system",
    "Tuning and emissions",
    "Spark plugs",
    "Fuel system",
    "Service checks and adjustments",
    "Lubricants and capacities > Preferred engine oil",
    "Lubricants and capacities > Engine oil options",
    "Lubricants and capacities > Other lubricants and capacities",
    "Tightening torques",
    "Tightening torques > Cylinder head",
    "Tightening torques > Other engine tightening torques",
    "Tightening torques > Chassis tightening torques",
    "Starting and charging",
    "Brake disc and drum dimensions",
    "Air conditioning",
];

pub const DIESEL_GROUP_ORDER: &[&str] = &[
    "Vehicle identification",
    "Injection system",
    "Tuning and emissions",
    "Starting and charging",
    "Glow plugs",
    "Service checks and adjustments",
    "Lubricants and capacities > Preferred engine oil",
    "Lubricants and capacities > Engine oil options",
    "Lubricants and capacities > Other lubricants and capacities",
    "Tightening torques",
    "Tightening torques > Cylinder head",
    "Tightening torques > Other engine tightening torques",
    "Tightening torques > Chassis tightening torques",
    "Brake disc and drum dimensions",
    "Air brakes",
    "Air conditioning",
];

pub const WA_GROUP_ORDER: &[&str] = &[
    "Header / Vehicle identity",
    "Dimensions",
    "Tightening torques",
    "Checking range - Front wheels",
    "Checking range - Front wheels / Setting data - All wheels (shared header)",
    "Setting data - All wheels",
];

pub fn group_for_item(root: &str, item_id: u32) -> &'static str {
    match root.to_uppercase().as_str() {
        "DIESELDATA" => match item_id {
            1..=13 => "Vehicle identification",
            14..=39 => "Injection system",
            40..=62 => "Tuning and emissions",
            63..=71 => "Starting and charging",
            72..=79 => "Glow plugs",
            80..=94 => "Service checks and adjustments",
            95..=100 => "Lubricants and capacities > Preferred engine oil",
            101..=161 => "Lubricants and capacities > Engine oil options",
            162..=202 => "Lubricants and capacities > Other lubricants and capacities",
            203 => "Tightening torques",
            204..=219 => "Tightening torques > Cylinder head",
            220..=255 => "Tightening torques > Other engine tightening torques",
            256..=298 => "Tightening torques > Chassis tightening torques",
            299..=346 => "Brake disc and drum dimensions",
            347..=351 => "Air brakes",
            352..=361 => "Air conditioning",
            _ => "Other",
        },
        "WAMDATA" => match item_id {
            1..=6 => "Header / Vehicle identity",
            7..=8 => "Dimensions",
            9..=11 => "Tightening torques",
            12..=18 => "Checking range - Front wheels",
            19..=21 => "Checking range - Front wheels / Setting data - All wheels (shared header)",
            22..=53 => "Setting data - All wheels",
            _ => "Other",
        },
        _ => match item_id {
            1..=24 => "Vehicle identification",
            25..=35 => "Ignition system",
            36..=62 => "Tuning and emissions",
            63..=80 => "Spark plugs",
            81..=95 => "Fuel system",
            96..=106 => "Service checks and adjustments",
            107..=112 => "Lubricants and capacities > Preferred engine oil",
            113..=173 => "Lubricants and capacities > Engine oil options",
            174..=210 => "Lubricants and capacities > Other lubricants and capacities",
            211 => "Tightening torques",
            212..=227 => "Tightening torques > Cylinder head",
            228..=258 => "Tightening torques > Other engine tightening torques",
            259..=275 => "Tightening torques > Chassis tightening torques",
            276..=285 => "Starting and charging",
            286..=310 => "Brake disc and drum dimensions",
            311..=320 => "Air conditioning",
            _ => "Other",
        },
    }
}

pub fn group_order_for_root(root: &str) -> &'static [&'static str] {
    match root.to_uppercase().as_str() {
        "DIESELDATA" => DIESEL_GROUP_ORDER,
        "WAMDATA" => WA_GROUP_ORDER,
        _ => PETROL_GROUP_ORDER,
    }
}

pub fn is_torque_group(group: &str) -> bool {
    group.starts_with("Tightening torques")
}

pub fn is_fluid_group(group: &str) -> bool {
    group.starts_with("Lubricants and capacities")
}
