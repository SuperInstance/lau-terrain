//! `lau-terrain` — A terrain renderer for agent-based worlds.
//!
//! The agent lives in a shell. The user sees a terrain — different views of
//! what the agent experiences. Same state, different lenses.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ─── CellType ───────────────────────────────────────────────────────────────

/// What occupies a single cell on the terrain.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CellType {
    Empty,
    Wall,
    Agent(String),
    Room(String),
    Hardware(String),
    Bridge(String),
    Energy(f64),
    Obstacle,
}

// ─── Direction ──────────────────────────────────────────────────────────────

/// Cardinal direction an agent can face.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

// ─── RoomType ───────────────────────────────────────────────────────────────

/// Thematic classification of a room.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RoomType {
    Engineering,
    Science,
    Security,
    Operations,
    Diplomacy,
    Hardware,
    Bridge,
    Common,
}

// ─── RenderMode ─────────────────────────────────────────────────────────────

/// How to render the terrain.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum RenderMode {
    MUD,
    JSON,
    ASCII,
    SVG,
    Narrative,
    Compact,
}

// ─── TerrainCell ────────────────────────────────────────────────────────────

/// A single cell in the terrain grid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerrainCell {
    pub position: (usize, usize),
    pub elevation: f64,
    pub agent_present: bool,
    pub room_id: Option<String>,
    pub energy_level: f64,
    pub cell_type: CellType,
}

impl TerrainCell {
    pub fn new(x: usize, y: usize) -> Self {
        Self {
            position: (x, y),
            elevation: 0.0,
            agent_present: false,
            room_id: None,
            energy_level: 0.0,
            cell_type: CellType::Empty,
        }
    }

    /// Returns true if an agent can walk through this cell.
    pub fn is_passable(&self) -> bool {
        matches!(
            self.cell_type,
            CellType::Empty
                | CellType::Agent(_)
                | CellType::Room(_)
                | CellType::Hardware(_)
                | CellType::Bridge(_)
                | CellType::Energy(_)
        )
    }

    /// Render this single cell in the given mode.
    pub fn render(&self, _mode: RenderMode) -> String {
        match &self.cell_type {
            CellType::Empty if self.energy_level > 0.0 => format!("⚡{:.1}", self.energy_level),
            CellType::Empty => "·".to_string(),
            CellType::Wall => "█".to_string(),
            CellType::Agent(id) => format!("@{}", id),
            CellType::Room(id) => format!("R:{}", id),
            CellType::Hardware(hw) => format!("H:{}", hw),
            CellType::Bridge(target) => format!("B→{}", target),
            CellType::Energy(amt) => format!("⚡{:.1}", amt),
            CellType::Obstacle => "X".to_string(),
        }
    }
}

// ─── Room ───────────────────────────────────────────────────────────────────

/// A PLATO room on the terrain — a structured environment with contents,
/// connections, and ambient state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub room_type: RoomType,
    pub contents: Vec<String>,
    pub connections: Vec<String>,
    pub energy_level: f64,
    pub temperature: f64,
    pub occupants: Vec<String>,
}

impl Room {
    pub fn new(id: &str, name: &str, room_type: RoomType) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            room_type,
            contents: Vec::new(),
            connections: Vec::new(),
            energy_level: 25.0,
            temperature: 21.0,
            occupants: Vec::new(),
        }
    }

    pub fn enter(&mut self, agent_id: &str) {
        if !self.occupants.contains(&agent_id.to_string()) {
            self.occupants.push(agent_id.to_string());
        }
    }

    pub fn leave(&mut self, agent_id: &str) {
        self.occupants.retain(|id| id != agent_id);
    }

    /// MUD-style description of the room.
    pub fn describe(&self) -> String {
        let exits = if self.connections.is_empty() {
            "none".to_string()
        } else {
            self.connections.join(", ")
        };
        format!(
            "[{}] {} — {} (energy: {:.1}, temp: {:.1}°C)\n  exits: {}\n  occupants: {}\n  contents: {}",
            self.id,
            self.name,
            room_type_label(&self.room_type),
            self.energy_level,
            self.temperature,
            exits,
            if self.occupants.is_empty() {
                "none".to_string()
            } else {
                self.occupants.join(", ")
            },
            if self.contents.is_empty() {
                "none".to_string()
            } else {
                self.contents.join(", ")
            },
        )
    }

    /// Render the room in the given mode.
    pub fn render(&self, mode: RenderMode) -> String {
        match mode {
            RenderMode::MUD => self.describe(),
            RenderMode::JSON => serde_json::to_string_pretty(self).unwrap_or_default(),
            RenderMode::Narrative => {
                let vibe = if self.temperature > 30.0 {
                    "sweltering"
                } else if self.temperature < 10.0 {
                    "chill"
                } else {
                    "comfortable"
                };
                let energy_desc = if self.energy_level > 80.0 {
                    "crackling with energy"
                } else if self.energy_level > 40.0 {
                    "humming steadily"
                } else {
                    "faintly thrumming"
                };
                format!(
                    "The {} is {} and {}. {}.",
                    self.name,
                    vibe,
                    energy_desc,
                    if self.occupants.is_empty() {
                        "No one else is here".to_string()
                    } else {
                        format!("Present: {}", self.occupants.join(", "))
                    }
                )
            }
            RenderMode::Compact => {
                format!(
                    "{} | {} occ={} cxn=[{}]",
                    self.id,
                    self.name,
                    self.occupants.len(),
                    self.connections.join(",")
                )
            }
            RenderMode::ASCII => {
                let occ = if self.occupants.is_empty() {
                    "∅".to_string()
                } else {
                    self.occupants.len().to_string()
                };
                format!("[{}] {} occ:{}", self.id, self.name, occ)
            }
            RenderMode::SVG => {
                format!(
                    concat!(
                        "<rect x='0' y='0' width='200' height='100' rx='8' fill='", "#446688", "' stroke='", "#88bbff", "' stroke-width='2'/>\n",
                        "<text x='100' y='25' text-anchor='middle' fill='white' font-size='14' font-weight='bold'>{}</text>\n",
                        "<text x='100' y='45' text-anchor='middle' fill='", "#ccddff", "' font-size='11'>{}</text>\n",
                        "<text x='100' y='60' text-anchor='middle' fill='", "#aaccff", "' font-size='10'>⚡{:.1} 🌡{:.1}°C</text>\n",
                        "<text x='100' y='80' text-anchor='middle' fill='", "#ddeeff", "' font-size='10'>occ: {}</text>"
                    ),
                    self.name,
                    room_type_label(&self.room_type),
                    self.energy_level,
                    self.temperature,
                    self.occupants.len()
                )
            }
        }
    }
}

fn room_type_label(rt: &RoomType) -> &str {
    match rt {
        RoomType::Engineering => "Engineering",
        RoomType::Science => "Science Lab",
        RoomType::Security => "Security",
        RoomType::Operations => "Operations",
        RoomType::Diplomacy => "Diplomacy Lounge",
        RoomType::Hardware => "Hardware Bay",
        RoomType::Bridge => "Bridge",
        RoomType::Common => "Common Area",
    }
}

// ─── AgentPosition ──────────────────────────────────────────────────────────

/// Where an agent is on the terrain and what it sees.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentPosition {
    pub agent_id: String,
    pub x: usize,
    pub y: usize,
    pub facing: Direction,
    pub visibility_radius: usize,
}

impl AgentPosition {
    pub fn new(agent_id: &str, x: usize, y: usize) -> Self {
        Self {
            agent_id: agent_id.to_string(),
            x,
            y,
            facing: Direction::North,
            visibility_radius: 5,
        }
    }

    pub fn move_to(&mut self, x: usize, y: usize) {
        self.x = x;
        self.y = y;
    }

    pub fn turn(&mut self, dir: Direction) {
        self.facing = dir;
    }

    /// Returns true if the target cell is within the agent's visibility radius.
    pub fn can_see(&self, target_x: usize, target_y: usize) -> bool {
        let dx = (self.x as isize - target_x as isize).unsigned_abs();
        let dy = (self.y as isize - target_y as isize).unsigned_abs();
        dx.max(dy) <= self.visibility_radius
    }
}

// ─── Bridge ─────────────────────────────────────────────────────────────────

/// Connection to another terrain (another agent's world).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bridge {
    pub id: String,
    pub position: (usize, usize),
    pub target_agent: String,
    pub target_terrain: String,
    pub status: BridgeStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BridgeStatus {
    Active,
    Inactive,
    Blocked,
}

impl Bridge {
    pub fn new(id: &str, x: usize, y: usize, target: &str) -> Self {
        Self {
            id: id.to_string(),
            position: (x, y),
            target_agent: target.to_string(),
            target_terrain: format!("{}_terrain", target),
            status: BridgeStatus::Active,
        }
    }
}

// ─── TerrainMap ─────────────────────────────────────────────────────────────

/// The map of the agent's world — a 2D grid of cells with room and agent metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerrainMap {
    pub cells: Vec<Vec<TerrainCell>>,
    pub width: usize,
    pub height: usize,
    pub rooms: HashMap<String, Room>,
    pub agents: HashMap<String, AgentPosition>,
    pub bridges: Vec<Bridge>,
    pub energy_sources: Vec<(usize, usize, f64)>,
}

impl TerrainMap {
    pub fn new(width: usize, height: usize) -> Self {
        let mut cells = Vec::with_capacity(height);
        for y in 0..height {
            let mut row = Vec::with_capacity(width);
            for x in 0..width {
                let cell_type = if x == 0 || y == 0 || x == width - 1 || y == height - 1 {
                    CellType::Wall
                } else {
                    CellType::Empty
                };
                row.push(TerrainCell {
                    position: (x, y),
                    elevation: 0.0,
                    agent_present: false,
                    room_id: None,
                    energy_level: 0.0,
                    cell_type,
                });
            }
            cells.push(row);
        }
        Self {
            cells,
            width,
            height,
            rooms: HashMap::new(),
            agents: HashMap::new(),
            bridges: Vec::new(),
            energy_sources: Vec::new(),
        }
    }

    /// Place a room on the map, filling the rectangular region.
    pub fn place_room(&mut self, x: usize, y: usize, w: usize, h: usize, room: Room) {
        let room_id = room.id.clone();
        for dy in 0..h {
            for dx in 0..w {
                let cx = x + dx;
                let cy = y + dy;
                if cx < self.width && cy < self.height {
                    let cell_type = if dx == 0 || dy == 0 || dx == w - 1 || dy == h - 1 {
                        CellType::Wall
                    } else {
                        CellType::Room(room_id.clone())
                    };
                    self.cells[cy][cx].cell_type = cell_type;
                    self.cells[cy][cx].room_id = Some(room_id.clone());
                    self.cells[cy][cx].energy_level = room.energy_level;
                }
            }
        }
        self.rooms.insert(room.id.clone(), room);
    }

    /// Place an agent on the map.
    pub fn place_agent(&mut self, agent_id: &str, x: usize, y: usize) {
        if x < self.width && y < self.height {
            self.cells[y][x].cell_type = CellType::Agent(agent_id.to_string());
            self.cells[y][x].agent_present = true;
        }
        self.agents.insert(
            agent_id.to_string(),
            AgentPosition::new(agent_id, x, y),
        );
    }

    /// Place a hardware station on the map.
    pub fn place_hardware(&mut self, x: usize, y: usize, hw_type: &str) {
        if x < self.width && y < self.height {
            self.cells[y][x].cell_type = CellType::Hardware(hw_type.to_string());
        }
    }

    /// Place a bridge (portal to another terrain).
    pub fn place_bridge(&mut self, x: usize, y: usize, target: &str) {
        if x < self.width && y < self.height {
            self.cells[y][x].cell_type = CellType::Bridge(target.to_string());
        }
        let bridge_id = format!("bridge_{}_{}", x, y);
        self.bridges
            .push(Bridge::new(&bridge_id, x, y, target));
    }

    /// Deposit energy at a cell.
    pub fn deposit_energy(&mut self, x: usize, y: usize, amount: f64) {
        if x < self.width && y < self.height {
            self.cells[y][x].energy_level += amount;
            self.cells[y][x].cell_type = CellType::Energy(self.cells[y][x].energy_level);
        }
        self.energy_sources.push((x, y, amount));
    }

    /// Get a reference to a cell.
    pub fn get_cell(&self, x: usize, y: usize) -> Option<&TerrainCell> {
        self.cells.get(y).and_then(|row| row.get(x))
    }

    /// Get a mutable reference to a cell.
    pub fn get_cell_mut(&mut self, x: usize, y: usize) -> Option<&mut TerrainCell> {
        self.cells.get_mut(y).and_then(|row| row.get_mut(x))
    }

    /// Render the entire map in the given mode.
    pub fn render(&self, mode: RenderMode) -> String {
        match mode {
            RenderMode::JSON => serde_json::to_string_pretty(self).unwrap_or_default(),
            RenderMode::ASCII => {
                let mut out = String::new();
                for row in &self.cells {
                    for cell in row {
                        out.push_str(match &cell.cell_type {
                            CellType::Wall => "▓▓",
                            CellType::Agent(_) => "@@",
                            CellType::Room(_) => "░░",
                            CellType::Hardware(_) => "HH",
                            CellType::Bridge(_) => "==",
                            CellType::Energy(_) => "~~",
                            CellType::Obstacle => "XX",
                            CellType::Empty => "  ",
                        });
                    }
                    out.push('\n');
                }
                out
            }
            RenderMode::MUD => {
                let mut lines: Vec<String> = Vec::new();
                lines.push("═╡ TERRAIN MAP ╞═".to_string());
                for room in self.rooms.values() {
                    lines.push(room.describe());
                    lines.push(String::new());
                }
                lines.push("── Bridges ──".to_string());
                for bridge in &self.bridges {
                    let status_label = match bridge.status {
                        BridgeStatus::Active => "ACTIVE",
                        BridgeStatus::Inactive => "INACTIVE",
                        BridgeStatus::Blocked => "BLOCKED",
                    };
                    lines.push(format!(
                        "  {} → {} ({})",
                        bridge.id, bridge.target_agent, status_label
                    ));
                }
                lines.push(format!(
                    "\nMap: {}×{}, {} rooms, {} agents, {} energy sources",
                    self.width,
                    self.height,
                    self.rooms.len(),
                    self.agents.len(),
                    self.energy_sources.len(),
                ));
                lines.join("\n")
            }
            RenderMode::Narrative => {
                let mut parts: Vec<String> = Vec::new();
                parts.push(format!(
                    "A vast {} by {} grid stretches before you.",
                    self.width, self.height
                ));
                for room in self.rooms.values() {
                    parts.push(room.render(RenderMode::Narrative));
                }
                if !self.bridges.is_empty() {
                    let active: usize = self
                        .bridges
                        .iter()
                        .filter(|b| matches!(b.status, BridgeStatus::Active))
                        .count();
                    parts.push(format!(
                        "{} bridges connect this terrain to others, {} of them active.",
                        self.bridges.len(),
                        active
                    ));
                }
                if !self.energy_sources.is_empty() {
                    let total: f64 = self.energy_sources.iter().map(|e| e.2).sum();
                    parts.push(format!(
                        "Energy flows through the terrain — {:.1} total units across {} sources.",
                        total,
                        self.energy_sources.len()
                    ));
                }
                parts.join("\n\n")
            }
            RenderMode::Compact => {
                let room_summary: Vec<String> = self
                    .rooms
                    .values()
                    .map(|r| format!("{}:{}", r.id, r.occupants.len()))
                    .collect();
                format!(
                    "🌍 {}×{} | rooms=[{}] | agents={} | bridges={} | energy_srcs={}",
                    self.width,
                    self.height,
                    room_summary.join(","),
                    self.agents.len(),
                    self.bridges.len(),
                    self.energy_sources.len(),
                )
            }
            RenderMode::SVG => {
                let cell_size = 20;
                let svg_w = self.width * cell_size;
                let svg_h = self.height * cell_size;
                let mut rects = Vec::new();
                for y in 0..self.height {
                    for x in 0..self.width {
                        let cell = &self.cells[y][x];
                        let color = match &cell.cell_type {
                            CellType::Wall => "#334455",
                            CellType::Agent(_) => "#44ff88",
                            CellType::Room(_) => "#5588bb",
                            CellType::Hardware(_) => "#ff8844",
                            CellType::Bridge(_) => "#ff44ff",
                            CellType::Energy(_) => "#ffff44",
                            CellType::Obstacle => "#ff4444",
                            CellType::Empty => "#1a1a2e",
                        };
                        let label = match &cell.cell_type {
                            CellType::Agent(id) => format!(
                                concat!("<text x='{}' y='{}' fill='", "#000", "' font-size='10' text-anchor='middle'>{}</text>"),
                                x * cell_size + cell_size / 2,
                                y * cell_size + cell_size / 2 + 3,
                                id.chars().next().unwrap_or('?')
                            ),
                            _ => String::new(),
                        };
                        let energy_dot = if cell.energy_level > 0.0 {
                            format!(
                                concat!("<circle cx='{}' cy='{}' r='3' fill='", "#ffff88", "' opacity='0.8'/>"),
                                x * cell_size + 15,
                                y * cell_size + 5
                            )
                        } else {
                            String::new()
                        };
                        rects.push(format!(
                            concat!("<rect x='{}' y='{}' width='{}' height='{}' fill='{}' stroke='", "#334466", "' stroke-width='1'/>{} {}"),
                            x * cell_size,
                            y * cell_size,
                            cell_size,
                            cell_size,
                            color,
                            energy_dot,
                            label,
                        ));
                    }
                }
                format!(
                    concat!("<svg xmlns='http://www.w3.org/2000/svg' width='{}' height='{}'>\n",
                            "<rect width='100%' height='100%' fill='", "#0d0d1a", "'/>\n{}",
                            "</svg>"),
                    svg_w,
                    svg_h,
                    rects.join("\n")
                )
            }
        }
    }

    /// Render a local view centered on (x, y) with the given radius.
    pub fn render_local(&self, x: usize, y: usize, radius: usize, mode: RenderMode) -> String {
        let x_min = x.saturating_sub(radius);
        let x_max = (x + radius).min(self.width - 1);
        let y_min = y.saturating_sub(radius);
        let y_max = (y + radius).min(self.height - 1);

        match mode {
            RenderMode::ASCII => {
                let mut out = String::new();
                for cy in y_min..=y_max {
                    for cx in x_min..=x_max {
                        let cell = &self.cells[cy][cx];
                        if cx == x && cy == y {
                            out.push_str("##");
                        } else {
                            out.push_str(match &cell.cell_type {
                                CellType::Wall => "▓▓",
                                CellType::Agent(_) => "@@",
                                CellType::Room(_) => "░░",
                                CellType::Hardware(_) => "HH",
                                CellType::Bridge(_) => "==",
                                CellType::Energy(_) => "~~",
                                CellType::Obstacle => "XX",
                                CellType::Empty => "  ",
                            });
                        }
                    }
                    out.push('\n');
                }
                out
            }
            RenderMode::MUD => {
                let cell = &self.cells[y][x];
                match &cell.cell_type {
                    CellType::Room(room_id) => {
                        if let Some(room) = self.rooms.get(room_id) {
                            let nearby: Vec<String> = self
                                .agents
                                .values()
                                .filter(|a| {
                                    let dx = (a.x as isize - x as isize).unsigned_abs();
                                    let dy = (a.y as isize - y as isize).unsigned_abs();
                                    dx.max(dy) <= radius && a.agent_id != "you"
                                })
                                .map(|a| a.agent_id.clone())
                                .collect();
                            format!(
                                "{}\n\nYou can also detect: {} nearby entity(ies)",
                                room.describe(),
                                nearby.len()
                            )
                        } else {
                            "An undefined room.".to_string()
                        }
                    }
                    CellType::Empty => "An empty corridor.".to_string(),
                    CellType::Hardware(hw) => format!("A {} hardware terminal.", hw),
                    CellType::Bridge(target) => format!("A bridge to {}", target),
                    CellType::Energy(v) => format!("An energy field ({:.1} units).", v),
                    CellType::Obstacle | CellType::Wall => "You can't be here.".to_string(),
                    CellType::Agent(id) => format!("You see agent {}.", id),
                }
            }
            _ => self.render(mode),
        }
    }

    /// Render from a specific agent's perspective.
    pub fn agent_view(&self, agent_id: &str, mode: RenderMode) -> String {
        if let Some(agent) = self.agents.get(agent_id) {
            self.render_local(agent.x, agent.y, agent.visibility_radius, mode)
        } else {
            format!("No agent '{}' on the map.", agent_id)
        }
    }

    /// Get nearby cells within a radius, returning cell references and distance.
    pub fn neighborhood(
        &self,
        x: usize,
        y: usize,
        radius: usize,
    ) -> Vec<(&TerrainCell, f64)> {
        let mut result = Vec::new();
        let x_min = x.saturating_sub(radius);
        let x_max = (x + radius).min(self.width.saturating_sub(1));
        let y_min = y.saturating_sub(radius);
        let y_max = (y + radius).min(self.height.saturating_sub(1));

        for cy in y_min..=y_max {
            for cx in x_min..=x_max {
                if let Some(cell) = self.get_cell(cx, cy) {
                    let dx = (x as f64 - cx as f64).abs();
                    let dy = (y as f64 - cy as f64).abs();
                    let dist = (dx * dx + dy * dy).sqrt();
                    result.push((cell, dist));
                }
            }
        }
        result.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        result
    }
}

// ─── TerrainRenderer ────────────────────────────────────────────────────────

/// The rendering engine — delegates to TerrainMap methods for each mode.
pub struct TerrainRenderer {
    pub map: TerrainMap,
}

impl TerrainRenderer {
    pub fn new(map: TerrainMap) -> Self {
        Self { map }
    }

    pub fn render_mud(&self, agent_id: &str) -> String {
        if let Some(agent) = self.map.agents.get(agent_id) {
            let cell = &self.map.cells[agent.y][agent.x];
            match &cell.cell_type {
                CellType::Room(room_id) => {
                    if let Some(room) = self.map.rooms.get(room_id) {
                        let exits = self.local_exits(agent.x, agent.y);
                        format!(
                            "{}\n\n{}",
                            room.describe(),
                            if exits.is_empty() {
                                String::new()
                            } else {
                                format!("Local exits: {}", exits.join(", "))
                            }
                        )
                    } else {
                        format!(
                            "You are in an unregistered room at ({}, {}).",
                            agent.x, agent.y
                        )
                    }
                }
                _ => {
                    // If the agent's own cell type is Agent(self), treat as empty/room
                    let effective_cell_type = match &cell.cell_type {
                        CellType::Agent(id) if id == agent_id => {
                            // Agent is standing on terrain — check room_id
                            if let Some(rid) = &cell.room_id {
                                if self.map.rooms.contains_key(rid) {
                                    CellType::Room(rid.clone())
                                } else {
                                    CellType::Empty
                                }
                            } else {
                                CellType::Empty
                            }
                        }
                        other => other.clone(),
                    };
                    let terrain_type = match &effective_cell_type {
                        CellType::Empty => "open corridor",
                        CellType::Wall => "wall (shouldn't be here)",
                        CellType::Agent(id) => {
                            return format!("You occupy the same space as {}.", id);
                        }
                        CellType::Room(_) => {
                            // Re-run with room match
                            if let Some(rid) = &cell.room_id
                                && let Some(room) = self.map.rooms.get(rid) {
                                    let exits = self.local_exits(agent.x, agent.y);
                                    return format!(
                                        "{}\n\n{}",
                                        room.describe(),
                                        if exits.is_empty() {
                                            String::new()
                                        } else {
                                            format!("Local exits: {}", exits.join(", "))
                                        }
                                    );
                                }
                            "room (undefined)"
                        }
                        CellType::Hardware(hw) => {
                            return format!("You are at a {} terminal.", hw);
                        }
                        CellType::Bridge(_) => "a bridge portal",
                        CellType::Energy(v) => {
                            return format!("You are in an energy field ({:.1}).", v);
                        }
                        CellType::Obstacle => "an obstacle",
                    };
                    let mut line = format!(
                        "You are in {} at ({}, {}).",
                        terrain_type, agent.x, agent.y
                    );
                    let mut descriptions: Vec<String> = Vec::new();
                    for (id, room) in &self.map.rooms {
                        let _ = id;
                        if let Some((rx, ry)) = self.find_room_position(id) {
                            let dist = (((agent.x as isize - rx).pow(2)
                                + (agent.y as isize - ry).pow(2))
                                as f64)
                                .sqrt();
                            if dist < 10.0 && dist > 0.0 {
                                descriptions.push(format!(
                                    "{} ({:.0}m {})",
                                    room.name,
                                    dist,
                                    dir_label(agent.x, agent.y, rx, ry)
                                ));
                            }
                        }
                    }
                    if !descriptions.is_empty() {
                        line.push_str("\nNearby: ");
                        line.push_str(&descriptions.join(", "));
                    }
                    line
                }
            }
        } else {
            format!("No agent '{}' found.", agent_id)
        }
    }

    fn local_exits(&self, x: usize, y: usize) -> Vec<String> {
        let mut exits = Vec::new();
        let dirs: [(isize, isize, &str); 4] = [
            (0, 1, "south"),
            (0, -1, "north"),
            (1, 0, "east"),
            (-1, 0, "west"),
        ];
        for (dx, dy, label) in &dirs {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx >= 0 && ny >= 0 && nx < self.map.width as isize && ny < self.map.height as isize {
                let cell = &self.map.cells[ny as usize][nx as usize];
                if cell.is_passable() {
                    exits.push(label.to_string());
                }
            }
        }
        exits
    }

    fn find_room_position(&self, room_id: &str) -> Option<(isize, isize)> {
        for y in 0..self.map.height {
            for x in 0..self.map.width {
                if self.map.cells[y][x].room_id.as_deref() == Some(room_id) {
                    return Some((x as isize, y as isize));
                }
            }
        }
        None
    }

    pub fn render_json(&self) -> String {
        self.map.render(RenderMode::JSON)
    }

    pub fn render_ascii(&self) -> String {
        self.map.render(RenderMode::ASCII)
    }

    pub fn render_narrative(&self, agent_id: &str) -> String {
        let agent = self.map.agents.get(agent_id);
        let pos = agent.map(|a| format!("at ({}, {})", a.x, a.y));
        let mut parts: Vec<String> = Vec::new();

        parts.push(match pos {
            Some(p) => format!("You are {}", p),
            None => "You drift in the void between terrains.".to_string(),
        });

        for room in self.map.rooms.values() {
            parts.push(room.render(RenderMode::Narrative));
        }

        let relayed = self
            .map
            .energy_sources
            .iter()
            .map(|e| format!("  ({}, {}): +{:.1}", e.0, e.1, e.2))
            .collect::<Vec<_>>()
            .join("\n");
        if !relayed.is_empty() {
            parts.push(format!("Energy pulses through the terrain:\n{}", relayed));
        }

        parts.join("\n\n")
    }

    pub fn render_compact(&self, agent_id: &str) -> String {
        let agent = self.map.agents.get(agent_id);
        match agent {
            Some(a) => {
                let cell = &self.map.cells[a.y][a.x];
                format!(
                    "📍 {} → {} facing {:?} | terrain {}×{} {} rooms {} bridges",
                    agent_id,
                    match &cell.cell_type {
                        CellType::Room(id) => format!("in {}", id),
                        CellType::Empty => "in corridor".to_string(),
                        CellType::Hardware(hw) => format!("at {}", hw),
                        CellType::Bridge(t) => format!("near bridge to {}", t),
                        CellType::Energy(v) => format!("in energy ({:.1})", v),
                        CellType::Wall => "at wall".to_string(),
                        CellType::Obstacle => "blocked".to_string(),
                        CellType::Agent(id) => format!("with {}", id),
                    },
                    a.facing,
                    self.map.width,
                    self.map.height,
                    self.map.rooms.len(),
                    self.map.bridges.len(),
                )
            }
            None => format!("❌ {} not found on terrain", agent_id),
        }
    }

    pub fn render_room(&self, room_id: &str, mode: RenderMode) -> String {
        match self.map.rooms.get(room_id) {
            Some(room) => room.render(mode),
            None => format!("Room '{}' not found.", room_id),
        }
    }

    pub fn render_agent_status(&self, agent_id: &str) -> String {
        match self.map.agents.get(agent_id) {
            Some(agent) => {
                let cell = &self.map.cells[agent.y][agent.x];
                let energy = cell.energy_level;
                format!(
                    "📡 AGENT: {} | Position: ({}, {}) | Facing: {:?} | Energy: {:.1} | Radius: {}",
                    agent_id, agent.x, agent.y, agent.facing, energy, agent.visibility_radius
                )
            }
            None => format!("Agent '{}' not found.", agent_id),
        }
    }
}

fn dir_label(ax: usize, ay: usize, bx: isize, by: isize) -> String {
    let dx = bx - ax as isize;
    let dy = by - ay as isize;
    let mut parts = Vec::new();
    if dy < 0 {
        parts.push("north");
    } else if dy > 0 {
        parts.push("south");
    }
    if dx < 0 {
        parts.push("west");
    } else if dx > 0 {
        parts.push("east");
    }
    parts.join("-")
}

// ─── TerrainBuilder ─────────────────────────────────────────────────────────

/// Fluent API for constructing terrains.
pub struct TerrainBuilder {
    map: TerrainMap,
}

impl TerrainBuilder {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            map: TerrainMap::new(width, height),
        }
    }

    pub fn add_room(mut self, x: usize, y: usize, w: usize, h: usize, room: Room) -> Self {
        self.map.place_room(x, y, w, h, room);
        self
    }

    pub fn add_agent(mut self, agent_id: &str, x: usize, y: usize) -> Self {
        self.map.place_agent(agent_id, x, y);
        self
    }

    pub fn add_hardware(mut self, x: usize, y: usize, hw_type: &str) -> Self {
        self.map.place_hardware(x, y, hw_type);
        self
    }

    pub fn add_bridge(mut self, x: usize, y: usize, target: &str) -> Self {
        self.map.place_bridge(x, y, target);
        self
    }

    pub fn add_energy_source(mut self, x: usize, y: usize, amount: f64) -> Self {
        self.map.deposit_energy(x, y, amount);
        self
    }

    pub fn build(self) -> TerrainMap {
        self.map
    }
}

// ─── Default Ship ───────────────────────────────────────────────────────────

/// Pre-built terrain: a 40×20 starship deck plan for a Hermes agent.
pub fn default_ship() -> TerrainMap {
    use RoomType::*;

    let mut builder = TerrainBuilder::new(40, 20);

    // Engineering
    let mut eng_room = Room::new("engineering", "Main Engineering", Engineering);
    eng_room.contents = vec![
        "motor_controller".to_string(),
        "sensor_array".to_string(),
        "reactor_core".to_string(),
    ];
    eng_room.energy_level = 85.0;
    eng_room.temperature = 32.0;
    eng_room.connections = vec!["science".to_string(), "operations".to_string()];
    builder = builder.add_room(2, 2, 7, 5, eng_room);

    // Science Lab
    let mut sci_room = Room::new("science", "Science Lab", Science);
    sci_room.contents = vec!["spectrometer".to_string(), "data_banks".to_string()];
    sci_room.energy_level = 45.0;
    sci_room.connections = vec!["engineering".to_string()];
    builder = builder.add_room(12, 2, 7, 5, sci_room);

    // Operations Center
    let mut ops_room = Room::new("operations", "Operations Center", Operations);
    ops_room.contents = vec!["command_console".to_string(), "tactical_display".to_string()];
    ops_room.connections = vec!["engineering".to_string(), "security".to_string()];
    builder = builder.add_room(22, 2, 7, 5, ops_room);

    // Security
    let mut sec_room = Room::new("security", "Security Station", Security);
    sec_room.contents = vec!["weapons_locker".to_string(), "scanner_array".to_string()];
    sec_room.connections = vec!["operations".to_string()];
    builder = builder.add_room(32, 2, 6, 5, sec_room);

    // Diplomacy Lounge
    let mut dip_room = Room::new("diplomacy", "Diplomacy Lounge", Diplomacy);
    dip_room.contents = vec!["negotiation_table".to_string(), "ambient_lighting".to_string()];
    dip_room.energy_level = 15.0;
    dip_room.temperature = 23.0;
    builder = builder.add_room(2, 10, 7, 5, dip_room);

    // Hardware Bay
    let mut hw_room = Room::new("hardware_bay", "Hardware Bay", Hardware);
    hw_room.contents = vec![
        "drone_charger".to_string(),
        "repair_arm".to_string(),
        "spare_parts".to_string(),
    ];
    builder = builder.add_room(12, 10, 7, 5, hw_room);

    // Bridge
    let mut bridge_room = Room::new("bridge", "Command Bridge", Bridge);
    bridge_room.contents = vec!["helm".to_string(), "nav_console".to_string()];
    bridge_room.energy_level = 60.0;
    builder = builder.add_room(22, 10, 7, 5, bridge_room);

    // Common Area
    let mut common_room = Room::new("common", "Common Area", Common);
    common_room.contents = vec!["replicator".to_string(), "holo_table".to_string()];
    builder = builder.add_room(32, 10, 6, 5, common_room);

    // Hardware stations between rooms
    builder = builder
        .add_hardware(14, 5, "sensor_array")
        .add_hardware(24, 5, "engine_controller")
        .add_hardware(34, 5, "shield_emitter")
        .add_hardware(16, 7, "data_router")
        .add_hardware(26, 7, "power_conduit")
        .add_hardware(36, 7, "life_support");

    // Bridge connections to other terrains
    builder = builder
        .add_bridge(25, 12, "plato")
        .add_bridge(26, 12, "mud")
        .add_bridge(27, 12, "hermes_mesh");

    // Energy sources
    builder = builder
        .add_energy_source(21, 1, 50.0)
        .add_energy_source(22, 1, 30.0)
        .add_energy_source(5, 16, 75.0)
        .add_energy_source(35, 16, 40.0);

    // Agents
    builder = builder
        .add_agent("Engineering_Archetype", 4, 5)
        .add_agent("Science_Archetype", 14, 4)
        .add_agent("Security_Archetype", 34, 4)
        .add_agent("Diplomacy_Archetype", 4, 12)
        .add_agent("Ops_Archetype", 24, 4);

    builder.build()
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── TerrainCell tests ──────────────────────────────────────────────

    #[test]
    fn test_terrain_cell_new() {
        let cell = TerrainCell::new(5, 10);
        assert_eq!(cell.position, (5, 10));
        assert_eq!(cell.elevation, 0.0);
        assert!(!cell.agent_present);
        assert!(cell.room_id.is_none());
        assert_eq!(cell.energy_level, 0.0);
        assert_eq!(cell.cell_type, CellType::Empty);
    }

    #[test]
    fn test_is_passable_variants() {
        let empty = TerrainCell { cell_type: CellType::Empty, ..TerrainCell::new(0, 0) };
        assert!(empty.is_passable());

        let wall = TerrainCell { cell_type: CellType::Wall, ..TerrainCell::new(0, 0) };
        assert!(!wall.is_passable());

        let obs = TerrainCell { cell_type: CellType::Obstacle, ..TerrainCell::new(0, 0) };
        assert!(!obs.is_passable());

        let room = TerrainCell { cell_type: CellType::Room("r1".into()), ..TerrainCell::new(0, 0) };
        assert!(room.is_passable());

        let hw = TerrainCell { cell_type: CellType::Hardware("scanner".into()), ..TerrainCell::new(0, 0) };
        assert!(hw.is_passable());

        let bridge = TerrainCell { cell_type: CellType::Bridge("plato".into()), ..TerrainCell::new(0, 0) };
        assert!(bridge.is_passable());

        let energy = TerrainCell { cell_type: CellType::Energy(10.0), ..TerrainCell::new(0, 0) };
        assert!(energy.is_passable());
    }

    #[test]
    fn test_cell_render_modes() {
        let cell = TerrainCell::new(0, 0);
        assert_eq!(cell.render(RenderMode::ASCII), "·");
    }

    // ── TerrainMap tests ───────────────────────────────────────────────

    #[test]
    fn test_map_new_has_perimeter_walls() {
        let map = TerrainMap::new(10, 10);
        // Top-left corner
        assert_eq!(map.cells[0][0].cell_type, CellType::Wall);
        // Top-right corner
        assert_eq!(map.cells[0][9].cell_type, CellType::Wall);
        // Bottom-left
        assert_eq!(map.cells[9][0].cell_type, CellType::Wall);
        // Bottom-right
        assert_eq!(map.cells[9][9].cell_type, CellType::Wall);
        // Interior
        assert_eq!(map.cells[5][5].cell_type, CellType::Empty);
    }

    #[test]
    fn test_place_room() {
        let mut map = TerrainMap::new(20, 20);
        let room = Room::new("test_room", "Test Room", RoomType::Science);
        map.place_room(5, 5, 6, 6, room);
        assert!(map.rooms.contains_key("test_room"));
        // Interior should have Room cell type
        assert_eq!(map.cells[7][7].cell_type, CellType::Room("test_room".into()));
        // Edge should be wall
        assert_eq!(map.cells[5][5].cell_type, CellType::Wall);
    }

    #[test]
    fn test_place_agent() {
        let mut map = TerrainMap::new(20, 20);
        map.place_agent("alpha", 10, 10);
        assert!(map.agents.contains_key("alpha"));
        assert_eq!(map.cells[10][10].cell_type, CellType::Agent("alpha".into()));
        assert!(map.cells[10][10].agent_present);
    }

    #[test]
    fn test_place_hardware() {
        let mut map = TerrainMap::new(20, 20);
        map.place_hardware(7, 8, "drone_charger");
        assert_eq!(
            map.cells[8][7].cell_type,
            CellType::Hardware("drone_charger".into())
        );
    }

    #[test]
    fn test_place_bridge() {
        let mut map = TerrainMap::new(20, 20);
        map.place_bridge(15, 15, "plato");
        assert_eq!(map.cells[15][15].cell_type, CellType::Bridge("plato".into()));
        assert_eq!(map.bridges.len(), 1);
        assert_eq!(map.bridges[0].target_agent, "plato");
    }

    #[test]
    fn test_deposit_energy() {
        let mut map = TerrainMap::new(20, 20);
        map.deposit_energy(10, 10, 42.0);
        assert_eq!(map.cells[10][10].energy_level, 42.0);
        assert_eq!(map.energy_sources.len(), 1);
    }

    #[test]
    fn test_get_cell() {
        let map = TerrainMap::new(10, 10);
        assert!(map.get_cell(5, 5).is_some());
        assert!(map.get_cell(99, 99).is_none());
    }

    #[test]
    fn test_get_cell_mut() {
        let mut map = TerrainMap::new(10, 10);
        if let Some(cell) = map.get_cell_mut(3, 3) {
            cell.elevation = 7.5;
        }
        assert_eq!(map.cells[3][3].elevation, 7.5);
    }

    #[test]
    fn test_render_ascii() {
        let map = TerrainMap::new(5, 5);
        let out = map.render(RenderMode::ASCII);
        assert!(!out.is_empty());
        assert!(out.contains('▓'));
    }

    #[test]
    fn test_render_json() {
        let mut map = TerrainMap::new(10, 10);
        map.place_agent("test_agent", 3, 4);
        let json = map.render(RenderMode::JSON);
        assert!(json.contains("test_agent"));
        assert!(json.contains("width"));
    }

    #[test]
    fn test_render_compact() {
        let mut map = TerrainMap::new(10, 10);
        map.place_agent("alice", 5, 5);
        let out = map.render(RenderMode::Compact);
        assert!(out.contains("10×10"));
    }

    #[test]
    fn test_render_narrative() {
        let mut map = TerrainMap::new(10, 10);
        map.place_room(2, 2, 4, 4, Room::new("r1", "Quiet Room", RoomType::Common));
        let out = map.render(RenderMode::Narrative);
        assert!(out.contains("stretches before you"));
        assert!(out.contains("Quiet Room"));
    }

    #[test]
    fn test_render_svg() {
        let map = TerrainMap::new(5, 5);
        let svg = map.render(RenderMode::SVG);
        assert!(svg.starts_with("<svg"));
        assert!(svg.contains("</svg>"));
    }

    #[test]
    fn test_render_local_ascii() {
        let map = TerrainMap::new(10, 10);
        let local = map.render_local(5, 5, 2, RenderMode::ASCII);
        assert!(local.contains("##")); // center marker
    }

    #[test]
    fn test_agent_view() {
        let mut map = TerrainMap::new(10, 10);
        map.place_agent("watcher", 5, 5);
        let view = map.agent_view("watcher", RenderMode::ASCII);
        assert!(view.contains("##"));
    }

    #[test]
    fn test_agent_view_missing() {
        let map = TerrainMap::new(10, 10);
        let view = map.agent_view("ghost", RenderMode::ASCII);
        assert!(view.contains("No agent 'ghost'"));
    }

    #[test]
    fn test_neighborhood() {
        let map = TerrainMap::new(10, 10);
        let hood = map.neighborhood(5, 5, 2);
        assert!(!hood.is_empty());
        // Closest cell should be (5,5) itself
        assert_eq!(hood[0].1, 0.0);
    }

    #[test]
    fn test_neighborhood_out_of_bounds() {
        let map = TerrainMap::new(5, 5);
        let hood = map.neighborhood(0, 0, 10);
        // Should handle bounds gracefully
        assert!(!hood.is_empty());
    }

    // ── Room tests ─────────────────────────────────────────────────────

    #[test]
    fn test_room_new() {
        let room = Room::new("lab", "Bio Lab", RoomType::Science);
        assert_eq!(room.id, "lab");
        assert_eq!(room.name, "Bio Lab");
        assert!(room.contents.is_empty());
        assert!(room.occupants.is_empty());
    }

    #[test]
    fn test_room_enter_leave() {
        let mut room = Room::new("r1", "Test", RoomType::Common);
        room.enter("alice");
        assert_eq!(room.occupants, vec!["alice"]);
        // Entering again shouldn't duplicate
        room.enter("alice");
        assert_eq!(room.occupants, vec!["alice"]);
        room.enter("bob");
        assert_eq!(room.occupants, vec!["alice", "bob"]);
        room.leave("alice");
        assert_eq!(room.occupants, vec!["bob"]);
    }

    #[test]
    fn test_room_describe() {
        let mut room = Room::new("eng", "Engineering", RoomType::Engineering);
        room.contents = vec!["reactor".into(), "pump".into()];
        room.occupants = vec!["alice".into()];
        let desc = room.describe();
        assert!(desc.contains("Engineering"));
        assert!(desc.contains("reactor"));
        assert!(desc.contains("alice"));
    }

    #[test]
    fn test_room_render_mud() {
        let room = Room::new("test", "Test Room", RoomType::Common);
        let mud = room.render(RenderMode::MUD);
        assert!(mud.contains("Test Room"));
    }

    #[test]
    fn test_room_render_compact() {
        let room = Room::new("r1", "Lab", RoomType::Science);
        let compact = room.render(RenderMode::Compact);
        assert!(compact.contains("r1"));
        assert!(compact.contains("Lab"));
    }

    #[test]
    fn test_room_render_narrative() {
        let room = Room::new("r1", "Cozy Corner", RoomType::Common);
        let narr = room.render(RenderMode::Narrative);
        assert!(narr.contains("Cozy Corner"));
        assert!(narr.contains("comfortable"));
    }

    #[test]
    fn test_room_render_svg() {
        let room = Room::new("test", "Bridge", RoomType::Bridge);
        let svg = room.render(RenderMode::SVG);
        assert!(svg.contains("<rect"));
        assert!(svg.contains("Bridge"));
    }

    // ── AgentPosition tests ────────────────────────────────────────────

    #[test]
    fn test_agent_position_new() {
        let pos = AgentPosition::new("alpha", 5, 10);
        assert_eq!(pos.agent_id, "alpha");
        assert_eq!(pos.facing, Direction::North);
        assert_eq!(pos.visibility_radius, 5);
    }

    #[test]
    fn test_agent_move_to() {
        let mut pos = AgentPosition::new("alpha", 0, 0);
        pos.move_to(10, 20);
        assert_eq!(pos.x, 10);
        assert_eq!(pos.y, 20);
    }

    #[test]
    fn test_agent_turn() {
        let mut pos = AgentPosition::new("alpha", 0, 0);
        pos.turn(Direction::East);
        assert_eq!(pos.facing, Direction::East);
        pos.turn(Direction::South);
        assert_eq!(pos.facing, Direction::South);
    }

    #[test]
    fn test_can_see() {
        let pos = AgentPosition {
            agent_id: "alpha".into(),
            x: 10,
            y: 10,
            facing: Direction::North,
            visibility_radius: 3,
        };
        // Within radius
        assert!(pos.can_see(12, 12));
        assert!(pos.can_see(10, 10));
        // Beyond radius
        assert!(!pos.can_see(14, 14));
        assert!(!pos.can_see(10, 5));
    }

    // ── Bridge tests ───────────────────────────────────────────────────

    #[test]
    fn test_bridge_new() {
        let bridge = Bridge::new("b1", 5, 5, "plato");
        assert_eq!(bridge.id, "b1");
        assert_eq!(bridge.target_agent, "plato");
        assert_eq!(bridge.position, (5, 5));
        assert_eq!(bridge.status, BridgeStatus::Active);
    }

    #[test]
    fn test_bridge_status_serialization() {
        let b = Bridge::new("test", 0, 0, "target");
        // Default is Active
        assert_eq!(b.status, BridgeStatus::Active);
        let json = serde_json::to_string(&b).unwrap();
        assert!(json.contains("Active"));
    }

    // ── TerrainBuilder tests ───────────────────────────────────────────

    #[test]
    fn test_builder_empty() {
        let map = TerrainBuilder::new(5, 5).build();
        assert_eq!(map.width, 5);
        assert_eq!(map.height, 5);
        assert!(map.rooms.is_empty());
    }

    #[test]
    fn test_builder_full_chain() {
        let mut room = Room::new("lab", "Lab", RoomType::Science);
        room.contents = vec!["microscope".into()];
        let map = TerrainBuilder::new(20, 20)
            .add_room(2, 2, 5, 5, room)
            .add_agent("researcher", 4, 4)
            .add_hardware(7, 7, "terminal")
            .add_bridge(10, 10, "other_world")
            .add_energy_source(15, 15, 100.0)
            .build();

        assert!(map.rooms.contains_key("lab"));
        assert!(map.agents.contains_key("researcher"));
        assert_eq!(map.bridges.len(), 1);
        assert_eq!(map.energy_sources.len(), 1);
    }

    // ── TerrainRenderer tests ──────────────────────────────────────────

    #[test]
    fn test_renderer_new() {
        let map = TerrainMap::new(10, 10);
        let renderer = TerrainRenderer::new(map);
        assert_eq!(renderer.map.width, 10);
    }

    #[test]
    fn test_renderer_mud_in_room() {
        let mut map = TerrainMap::new(20, 20);
        map.place_agent("scientist", 5, 5);
        map.place_room(2, 2, 6, 6, Room::new("lab", "Lab", RoomType::Science));
        let renderer = TerrainRenderer::new(map);
        let mud = renderer.render_mud("scientist");
        // Agent on Room cell: render_mud checks room_id
        assert!(mud.contains("Lab") || mud.contains("unregistered"));
    }

    #[test]
    fn test_renderer_mud_in_corridor() {
        let mut map = TerrainMap::new(20, 20);
        map.place_room(2, 2, 5, 5, Room::new("lab", "Lab", RoomType::Science));
        map.place_agent("wanderer", 9, 9);
        let renderer = TerrainRenderer::new(map);
        let mud = renderer.render_mud("wanderer");
        assert!(mud.contains("corridor") || mud.contains("Nearby"));
    }

    #[test]
    fn test_renderer_mud_missing_agent() {
        let map = TerrainMap::new(10, 10);
        let renderer = TerrainRenderer::new(map);
        let mud = renderer.render_mud("ghost");
        assert!(mud.contains("No agent 'ghost'"));
    }

    #[test]
    fn test_renderer_json() {
        let map = TerrainMap::new(10, 10);
        let renderer = TerrainRenderer::new(map);
        let json = renderer.render_json();
        assert!(json.contains("width"));
    }

    #[test]
    fn test_renderer_ascii() {
        let map = TerrainMap::new(5, 5);
        let renderer = TerrainRenderer::new(map);
        let ascii = renderer.render_ascii();
        assert!(!ascii.is_empty());
    }

    #[test]
    fn test_renderer_narrative() {
        let mut map = TerrainMap::new(15, 15);
        map.place_room(2, 2, 5, 5, Room::new("office", "Office", RoomType::Operations));
        map.place_agent("manager", 4, 4);
        let renderer = TerrainRenderer::new(map);
        let narr = renderer.render_narrative("manager");
        assert!(narr.contains("Office"));
    }

    #[test]
    fn test_renderer_compact() {
        let mut map = TerrainMap::new(20, 20);
        map.place_agent("scout", 7, 8);
        let renderer = TerrainRenderer::new(map);
        let compact = renderer.render_compact("scout");
        assert!(compact.contains("scout"));
        assert!(compact.contains("20×20"));
    }

    #[test]
    fn test_renderer_compact_missing() {
        let map = TerrainMap::new(10, 10);
        let renderer = TerrainRenderer::new(map);
        let compact = renderer.render_compact("ghost");
        assert!(compact.contains("not found"));
    }

    #[test]
    fn test_renderer_room_found() {
        let mut map = TerrainMap::new(20, 20);
        map.place_room(2, 2, 5, 5, Room::new("test", "Test Room", RoomType::Common));
        let renderer = TerrainRenderer::new(map);
        let rendered = renderer.render_room("test", RenderMode::MUD);
        assert!(rendered.contains("Test Room"));
    }

    #[test]
    fn test_renderer_room_not_found() {
        let map = TerrainMap::new(10, 10);
        let renderer = TerrainRenderer::new(map);
        let rendered = renderer.render_room("nope", RenderMode::MUD);
        assert!(rendered.contains("not found"));
    }

    #[test]
    fn test_renderer_agent_status() {
        let mut map = TerrainMap::new(20, 20);
        map.place_agent("alpha", 5, 10);
        let renderer = TerrainRenderer::new(map);
        let status = renderer.render_agent_status("alpha");
        assert!(status.contains("alpha"));
        assert!(status.contains("(5, 10)"));
    }

    #[test]
    fn test_renderer_agent_status_missing() {
        let map = TerrainMap::new(10, 10);
        let renderer = TerrainRenderer::new(map);
        let status = renderer.render_agent_status("missing");
        assert!(status.contains("not found"));
    }

    // ── Default ship tests ─────────────────────────────────────────────

    #[test]
    fn test_default_ship_exists() {
        let ship = default_ship();
        assert_eq!(ship.width, 40);
        assert_eq!(ship.height, 20);
    }

    #[test]
    fn test_default_ship_has_rooms() {
        let ship = default_ship();
        assert!(ship.rooms.contains_key("engineering"));
        assert!(ship.rooms.contains_key("science"));
        assert!(ship.rooms.contains_key("security"));
        assert!(ship.rooms.contains_key("operations"));
        assert!(ship.rooms.contains_key("diplomacy"));
        assert!(ship.rooms.contains_key("hardware_bay"));
        assert!(ship.rooms.contains_key("bridge"));
        assert!(ship.rooms.contains_key("common"));
    }

    #[test]
    fn test_default_ship_has_agents() {
        let ship = default_ship();
        assert!(ship.agents.contains_key("Engineering_Archetype"));
        assert!(ship.agents.contains_key("Science_Archetype"));
    }

    #[test]
    fn test_default_ship_has_bridges() {
        let ship = default_ship();
        let bridge_agents: Vec<&str> = ship
            .bridges
            .iter()
            .map(|b| b.target_agent.as_str())
            .collect();
        assert!(bridge_agents.contains(&"plato"));
        assert!(bridge_agents.contains(&"mud"));
        assert!(bridge_agents.contains(&"hermes_mesh"));
    }

    #[test]
    fn test_default_ship_has_energy() {
        let ship = default_ship();
        assert!(!ship.energy_sources.is_empty());
    }

    #[test]
    fn test_default_ship_has_hardware() {
        let ship = default_ship();
        let hw_count = ship
            .cells
            .iter()
            .flatten()
            .filter(|c| matches!(c.cell_type, CellType::Hardware(_)))
            .count();
        assert!(hw_count > 0);
    }

    #[test]
    fn test_default_ship_render_modes() {
        let ship = default_ship();
        // Just ensure these don't panic
        let _ascii = ship.render(RenderMode::ASCII);
        let _compact = ship.render(RenderMode::Compact);
        let _narrative = ship.render(RenderMode::Narrative);
        let _mud = ship.render(RenderMode::MUD);
        let _json = ship.render(RenderMode::JSON);
        let _svg = ship.render(RenderMode::SVG);
    }

    #[test]
    fn test_default_ship_agent_views() {
        let ship = default_ship();
        let view = ship.agent_view("Engineering_Archetype", RenderMode::ASCII);
        assert!(view.contains("##"));
    }

    // ── Serialization tests ────────────────────────────────────────────

    #[test]
    fn test_cell_serde_roundtrip() {
        let cell = TerrainCell::new(3, 7);
        let json = serde_json::to_string(&cell).unwrap();
        let deser: TerrainCell = serde_json::from_str(&json).unwrap();
        assert_eq!(deser.position, cell.position);
        assert_eq!(deser.cell_type, cell.cell_type);
    }

    #[test]
    fn test_map_serde_roundtrip() {
        let mut map = TerrainMap::new(5, 5);
        map.place_agent("alpha", 2, 2);
        let json = serde_json::to_string(&map).unwrap();
        let deser: TerrainMap = serde_json::from_str(&json).unwrap();
        assert_eq!(deser.width, 5);
        assert!(deser.agents.contains_key("alpha"));
    }

    #[test]
    fn test_room_serde_roundtrip() {
        let mut room = Room::new("test", "Test Room", RoomType::Engineering);
        room.enter("alice");
        let json = serde_json::to_string(&room).unwrap();
        let deser: Room = serde_json::from_str(&json).unwrap();
        assert_eq!(deser.id, "test");
        assert_eq!(deser.occupants, vec!["alice"]);
    }

    #[test]
    fn test_enum_serialization() {
        // Ensure all cell types serialize
        let types = vec![
            CellType::Empty,
            CellType::Wall,
            CellType::Agent("a".into()),
            CellType::Room("r".into()),
            CellType::Hardware("h".into()),
            CellType::Bridge("b".into()),
            CellType::Energy(42.5),
            CellType::Obstacle,
        ];
        for ct in types {
            let json = serde_json::to_string(&ct).unwrap();
            let _deser: CellType = serde_json::from_str(&json).unwrap();
        }
    }

    #[test]
    fn test_render_mode_serialization() {
        let modes = vec![
            RenderMode::MUD,
            RenderMode::JSON,
            RenderMode::ASCII,
            RenderMode::SVG,
            RenderMode::Narrative,
            RenderMode::Compact,
        ];
        for mode in modes {
            let json = serde_json::to_string(&mode).unwrap();
            let _deser: RenderMode = serde_json::from_str(&json).unwrap();
        }
    }

    // ── Edge case tests ────────────────────────────────────────────────

    #[test]
    fn test_map_zero_size() {
        let map = TerrainMap::new(0, 0);
        assert_eq!(map.width, 0);
        assert_eq!(map.height, 0);
        // neighborhood should handle gracefully
        let hood = map.neighborhood(0, 0, 1);
        assert!(hood.is_empty());
    }

    #[test]
    fn test_place_out_of_bounds() {
        let mut map = TerrainMap::new(10, 10);
        // These should not panic
        map.place_agent("ghost", 100, 100);
        map.place_hardware(100, 100, "terminal");
        map.place_bridge(100, 100, "nowhere");
        map.deposit_energy(100, 100, 50.0);
    }

    #[test]
    fn test_large_map() {
        let map = TerrainMap::new(100, 100);
        assert_eq!(map.width, 100);
        assert_eq!(map.height, 100);
        let hood = map.neighborhood(50, 50, 10);
        assert_eq!(hood.len(), 441); // 21x21 grid
    }

    #[test]
    fn test_render_local_mud_empty() {
        let map = TerrainMap::new(10, 10);
        let mud = map.render_local(5, 5, 2, RenderMode::MUD);
        assert!(mud.contains("corridor"));
    }

    #[test]
    fn test_renderer_local_exits() {
        let mut map = TerrainMap::new(10, 10);
        map.place_room(2, 2, 5, 5, Room::new("center", "Center", RoomType::Common));
        map.place_agent("player", 4, 4);
        let renderer = TerrainRenderer::new(map);
        // Inside room, expect exits
        let mud = renderer.render_mud("player");
        // Should have local exits listed
        assert!(mud.contains("Local exits") || mud.contains("Center"));
    }
}
