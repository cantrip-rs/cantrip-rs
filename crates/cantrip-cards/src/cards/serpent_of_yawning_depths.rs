use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Krakens, Leviathans, Octopuses, and Serpents you control can't be blocked except by Krakens, Leviathans, Octopuses, and
/// Serpents." (CR 509.1b, 205.3m): the four words are read through this card's text (CR 612.2).
fn sea_monsters_are_blocked_only_by_sea_monsters(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    let words = q.words(source);
    let sea = [Subtype::Kraken, Subtype::Leviathan, Subtype::Octopus, Subtype::Serpent].map(|s| words.subtype(s));
    let is_one = |id| sea.iter().any(|&s| q.chars(id).has_subtype(s));
    q.controller(attacker) != q.controller(source) || !is_one(attacker) || is_one(blocker)
}

pub static CARD: CardDef = CardDef { block_rules: &[sea_monsters_are_blocked_only_by_sea_monsters], ..oracle::SERPENT_OF_YAWNING_DEPTHS };
