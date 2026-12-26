use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers};
use cantrip_oracle as oracle;

/// "You may turn target creature with a morph ability face down" (CR 608.2d, 708.2a).
fn may_turn_it_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0)
        && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&TURN_FACE_DOWN))?
    {
        morph::turn_face_down(g, &[creature]);
    }
    Ok(())
}

const TURN_FACE_DOWN: Question = Question::new("TurnFaceDown", "turn the target creature face down?", "", "Turn it face down", "Don't");

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{U}")), "Morph {2}{U}")],
    abilities: &[triggered(triggers::THIS_TURNED_FACE_UP, may_turn_it_face_down, "When this creature is turned face up, you may turn target creature with a morph ability face down.")
        .targets(&[target(morph::creature_with_a_morph_ability)])],
    ..oracle::MASTER_OF_THE_VEIL
};
