use serde::{Serialize, Deserialize};

// ** Helper Structs **

// -- Core --
#[derive(Clone, Serialize, Deserialize)]
pub struct Tile {
    pub kind: TileType,
    pub glyph: char,
}
impl Tile {
    pub fn new(kind: TileType) -> Self {
        let glyph: char = match kind {
            TileType::Wall => '#',
            TileType::Water => '~',
            TileType::Floor => '.',
            TileType::Door => '+',
            TileType::Entrance => '+',
            TileType::Debug => '?',
        };

        Self { kind, glyph }
    }
}

#[derive(Clone)]
pub struct CreatureType {
    pub species: CreatureSpecies,
    pub stage: EvolutionStage,
    pub body_size: BodySize,
}

#[derive(Clone, Debug)]
pub struct Personality {
    // each subfield -1.0 <-> 1.0
    pub temperament: Temperament,
    pub social: SocialPersonality,
    pub cognition: CognitiveStyle,
    pub morality: MoralDisposition,
    pub instincts: InstinctProfile,
    pub motivation: DriveProfile,
}

// -- Helper --
#[derive(Clone, Debug)]
pub struct Temperament {
    pub bravery: f32, // cowardly <-> brave
    pub aggression: f32, // passive <-> aggressive
    pub calmness: f32, // volatile <-> calm
    pub patience: f32, // impatient <-> patient
    pub boldness: f32, // timid <-> bold
    pub resilience: f32, // fragile <-> resilient
}

#[derive(Clone, Debug)]
pub struct SocialPersonality {
    pub sociability: f32, // solitary <-> social
    pub friendliness: f32, // cold <-> warm
    pub loyalty: f32, // disloyal <-> loyal
    pub trust: f32, // suspicious <-> trusting
    pub dominance: f32, // submissive <-> dominant
    pub empathy: f32, // callous <-> empathetic
}

#[derive(Clone, Debug)]
pub struct CognitiveStyle {
    pub curiosity: f32, // cautious <-> curious
    pub cunning: f32, // direct <-> scheming
    pub discipline: f32, // impulsive <-> disciplined
    pub focus: f32, // scattered <-> focused
    pub adaptability: f32, // rigid <-> adaptable
    pub creativity: f32, // literal <-> inventive
}

#[derive(Clone, Debug)]
pub struct MoralDisposition {
    pub honesty: f32, // deceitful <-> honest
    pub mercy: f32, // cruel <-> merciful
    pub greed: f32, // generous <-> greedy
    pub honor: f32, // dishonorable <-> honorable
    pub obedience: f32, // rebellious <-> obedient
    pub fairness: f32, // unfair <-> fair
}

#[derive(Clone, Debug)]
pub struct InstinctProfile {
    pub territoriality: f32, // tolerant <-> territorial
    pub pack_bond: f32, // lone <-> pack-oriented
    pub predator_drive: f32, // docile <-> predatory
    pub hoarding: f32, // unconcerned <-> hoarding
    pub protectiveness: f32, // detached <-> protective
    pub wanderlust: f32, // homebound <-> roaming
}

#[derive(Clone, Debug)]
pub struct DriveProfile {
    pub ambition: f32, // content <-> ambitious
    pub hunger: f32, // low appetite <-> consuming
    pub status_seeking: f32, // humble <-> status-driven
    pub playfulness: f32, // serious <-> playful
    pub laziness: f32, // diligent <-> lazy
    pub greed_for_power: f32, // indifferent <-> power-seeking
}

// ** Helper Enums **
#[derive(Clone, Debug)]
pub enum CreatureSpecies {
    Wolf,
    Slime,
    Imp,
    Spider,
    Goblin,
    Drake,
}

#[derive(Clone, Debug)]
pub enum EvolutionStage {
    Juvenile,
    Adult,
    Elder,
}

#[derive(Clone, Debug)]
pub enum BodySize {
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum TileType {
    Wall,
    Water,
    Floor,
    Door,
    Entrance,
    Debug,
}
impl TileType {
    pub fn name(&self) -> &'static str {
        match self {
            TileType::Wall => "Wall",
            TileType::Water => "Water",
            TileType::Floor => "Floor",
            TileType::Door => "Door",
            TileType::Entrance => "Entrance",
            TileType::Debug => "Debug",
        }
    }
}

// #[derive(Clone, Debug)]
// pub enum RoomTypeEnum {
//     Core,
//     Summoning,
//     Trap,
//     ManaWell,
//     Prison,
//     NA,
// }
