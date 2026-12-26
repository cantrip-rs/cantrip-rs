use cantrip_api::*;
use cantrip_mechanics::{morph, triggers};
use cantrip_oracle as oracle;

/// "Flip a coin. If you lose the flip, turn this creature face down." (CR 705.2, 708.2a).
fn flip_or_turn_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.flip_coin(item.controller) {
        return Ok(());
    }
    morph::turn_this_face_down(g, item)
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{5}{R}")), "Morph {5}{R}")],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        flip_or_turn_face_down,
        "At the beginning of your upkeep, flip a coin. If you lose the flip, turn this creature face down.",
    )],
    ..oracle::SKITTISH_VALESK
};
