use cantrip_api::*;
use cantrip_mechanics::{hand, morph, triggers};
use cantrip_oracle as oracle;

/// Morph {5}{G}{G} (CR 702.37). "When this creature is turned face up, you may put a creature card from your hand onto the battlefield."
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{5}{G}{G}")), "Morph {5}{G}{G}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        hand::may_put_a_creature_card_onto_battlefield,
        "When this creature is turned face up, you may put a creature card from your hand onto the battlefield.",
    )],
    ..oracle::ROOT_ELEMENTAL
};
