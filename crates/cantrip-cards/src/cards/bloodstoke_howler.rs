use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "Beast creatures you control get +3/+0 until end of turn" (CR 611.2c, 613.4c): the creatures you control as the trigger resolves
/// that are Beasts, this one among them, and none that comes later. Beast is a word of this card's text (CR 612.2). Morph {6}{R}
/// (CR 702.37a).
fn beasts_you_control_get_plus_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let beast = g.words(item.object).subtype(Subtype::Beast);
    effects::pump_creatures_where(g, item.object, |q, id| q.controller(id) == you && q.chars(id).has_subtype(beast), 3, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{6}{R}")), "Morph {6}{R}")],
    abilities: &[triggered(
        THIS_TURNED_FACE_UP,
        beasts_you_control_get_plus_three,
        "When this creature is turned face up, Beast creatures you control get +3/+0 until end of turn.",
    )],
    ..oracle::BLOODSTOKE_HOWLER
};
