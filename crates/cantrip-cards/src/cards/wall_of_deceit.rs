use cantrip_api::*;
use cantrip_mechanics::morph;
use cantrip_oracle as oracle;

/// Morph {U} (CR 702.37). "{3}: Turn this creature face down" (CR 708.2a): the ability is `morph::turn_this_face_down` for its source.
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{U}")), "Morph {U}")],
    abilities: &[ability(cost("{3}"), morph::turn_this_face_down, "{3}: Turn this creature face down.")],
    ..oracle::WALL_OF_DECEIT
};
