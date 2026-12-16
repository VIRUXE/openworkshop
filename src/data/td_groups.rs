//! Built-in section grouping ranges for Technical Data (petrol/diesel) and Wheel Alignment
//! `ITEM` IDs (`ENG/SCRIPT.IDF` supplies all field labels and units directly).

static PETROL_GROUP_ORDER: std::sync::LazyLock<Vec<&str>> = std::sync::LazyLock::new(|| vec![
    tr!("Vehicle identification"),
    tr!("Ignition system"),
    tr!("Tuning and emissions"),
    tr!("Spark plugs"),
    tr!("Fuel system"),
    tr!("Service checks and adjustments"),
    tr!("Lubricants and capacities > Preferred engine oil"),
    tr!("Lubricants and capacities > Engine oil options"),
    tr!("Lubricants and capacities > Other lubricants and capacities"),
    tr!("Tightening torques"),
    tr!("Tightening torques > Cylinder head"),
    tr!("Tightening torques > Other engine tightening torques"),
    tr!("Tightening torques > Chassis tightening torques"),
    tr!("Starting and charging"),
    tr!("Brake disc and drum dimensions"),
    tr!("Air conditioning"),
]);

static DIESEL_GROUP_ORDER: std::sync::LazyLock<Vec<&str>> = std::sync::LazyLock::new(|| vec![
    tr!("Vehicle identification"),
    tr!("Injection system"),
    tr!("Tuning and emissions"),
    tr!("Starting and charging"),
    tr!("Glow plugs"),
    tr!("Service checks and adjustments"),
    tr!("Lubricants and capacities > Preferred engine oil"),
    tr!("Lubricants and capacities > Engine oil options"),
    tr!("Lubricants and capacities > Other lubricants and capacities"),
    tr!("Tightening torques"),
    tr!("Tightening torques > Cylinder head"),
    tr!("Tightening torques > Other engine tightening torques"),
    tr!("Tightening torques > Chassis tightening torques"),
    tr!("Brake disc and drum dimensions"),
    tr!("Air brakes"),
    tr!("Air conditioning"),
]);

static WA_GROUP_ORDER: std::sync::LazyLock<Vec<&str>> = std::sync::LazyLock::new(|| vec![
    tr!("Header / Vehicle identity"),
    tr!("Dimensions"),
    tr!("Tightening torques"),
    tr!("Checking range - Front wheels"),
    tr!("Checking range - Front wheels / Setting data - All wheels (shared header)"),
    tr!("Setting data - All wheels"),
]);

pub fn group_for_item(root: &str, item_id: u32) -> &'static str {
    match root.to_uppercase().as_str() {
        "DIESELDATA" => match item_id {
            1..=13 => tr!("Vehicle identification"),
            14..=39 => tr!("Injection system"),
            40..=62 => tr!("Tuning and emissions"),
            63..=71 => tr!("Starting and charging"),
            72..=79 => tr!("Glow plugs"),
            80..=94 => tr!("Service checks and adjustments"),
            95..=100 => tr!("Lubricants and capacities > Preferred engine oil"),
            101..=161 => tr!("Lubricants and capacities > Engine oil options"),
            162..=202 => tr!("Lubricants and capacities > Other lubricants and capacities"),
            203 => tr!("Tightening torques"),
            204..=219 => tr!("Tightening torques > Cylinder head"),
            220..=255 => tr!("Tightening torques > Other engine tightening torques"),
            256..=298 => tr!("Tightening torques > Chassis tightening torques"),
            299..=346 => tr!("Brake disc and drum dimensions"),
            347..=351 => tr!("Air brakes"),
            352..=361 => tr!("Air conditioning"),
            _ => tr!("Other"),
        },
        "WAMDATA" => match item_id {
            1..=6 => tr!("Header / Vehicle identity"),
            7..=8 => tr!("Dimensions"),
            9..=11 => tr!("Tightening torques"),
            12..=18 => tr!("Checking range - Front wheels"),
            19..=21 => tr!("Checking range - Front wheels / Setting data - All wheels (shared header)"),
            22..=53 => tr!("Setting data - All wheels"),
            _ => tr!("Other"),
        },
        _ => match item_id {
            1..=24 => tr!("Vehicle identification"),
            25..=35 => tr!("Ignition system"),
            36..=62 => tr!("Tuning and emissions"),
            63..=80 => tr!("Spark plugs"),
            81..=95 => tr!("Fuel system"),
            96..=106 => tr!("Service checks and adjustments"),
            107..=112 => tr!("Lubricants and capacities > Preferred engine oil"),
            113..=173 => tr!("Lubricants and capacities > Engine oil options"),
            174..=210 => tr!("Lubricants and capacities > Other lubricants and capacities"),
            211 => tr!("Tightening torques"),
            212..=227 => tr!("Tightening torques > Cylinder head"),
            228..=258 => tr!("Tightening torques > Other engine tightening torques"),
            259..=275 => tr!("Tightening torques > Chassis tightening torques"),
            276..=285 => tr!("Starting and charging"),
            286..=310 => tr!("Brake disc and drum dimensions"),
            311..=320 => tr!("Air conditioning"),
            _ => tr!("Other"),
        },
    }
}

pub fn group_order_for_root(root: &str) -> &'static [&'static str] {
    match root.to_uppercase().as_str() {
        "DIESELDATA" => &DIESEL_GROUP_ORDER,
        "WAMDATA" => &WA_GROUP_ORDER,
        _ => &PETROL_GROUP_ORDER,
    }
}

pub fn is_torque_group(group: &str) -> bool {
    group.starts_with(tr!("Tightening torques"))
}

pub fn is_fluid_group(group: &str) -> bool {
    group.starts_with(tr!("Lubricants and capacities"))
}
