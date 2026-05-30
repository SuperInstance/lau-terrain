use lau_terrain::*;
fn main() {
    let mut map = TerrainMap::new(20, 20);
    map.place_room(2, 2, 5, 5, Room::new("lab", "Lab", RoomType::Science));
    map.place_agent("wanderer", 9, 9);
    let renderer = TerrainRenderer::new(map);
    let mud = renderer.render_mud("wanderer");
    println!("MUD OUTPUT:\n{}", mud);
    println!("---");
    println!("Contains 'corridor': {}", mud.contains("corridor"));
    println!("Contains 'Nearby': {}", mud.contains("Nearby"));
    println!("Contains 'Lab': {}", mud.contains("Lab"));
}
