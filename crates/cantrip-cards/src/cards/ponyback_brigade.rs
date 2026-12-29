use cantrip_api::*;
use cantrip_mechanics::{morph, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters or is turned face up, create three 1/1 red Goblin creature tokens" (CR 603.6a, 708.8). Morph
/// {2}{R}{W}{B} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{R}{W}{B}")), "Morph {2}{R}{W}{B}")],
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_TURNED_FACE_UP,
        tokens::create_goblins::<3>,
        "When this creature enters or is turned face up, create three 1/1 red Goblin creature tokens.",
    )],
    ..oracle::PONYBACK_BRIGADE
};
