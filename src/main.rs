use rr::Registry;

fn main() {
    let mut registry = Registry::new();

    let username = registry.insert(String::from("femnox"));
    let scores = registry.insert(vec![10_u32, 20, 30]);
    let online = registry.insert(true);

    if let Some(name) = registry.get(username) {
        println!("user #{}: {name}", username.id());
    }

    if let Some(values) = registry.get_mut(scores) {
        values.push(40);
    }

    println!("scores: {:?}", registry.get(scores));
    println!("online: {:?}", registry.get(online));
    println!("objects stored: {}", registry.len());

    registry.remove(online);
    println!("objects after removing online flag: {}", registry.len());
}
