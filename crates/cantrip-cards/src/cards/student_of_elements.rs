use cantrip_api::*;
use cantrip_mechanics::{effects, statics::{have_flying, your_creatures}};
use cantrip_oracle as oracle;

/// "When this creature has flying" (CR 603.8): a state trigger, whatever gives it flying (CR 702.9). It does not trigger again while it is
/// on the stack.
fn has_flying(q: &dyn Query, asker: &Asker) -> bool {
    q.chars(asker.source).has(Keyword::Flying)
}

/// Tobita, Master of Winds, the flipped half (CR 710.1b): "Creatures you control have flying" (CR 613.1f, 702.9).
pub static FLIPPED: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_creatures, have_flying, "Creatures you control have flying.")],
    ..oracle::TOBITA_MASTER_OF_WINDS
};

pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(has_flying, effects::flip_self, "When this creature has flying, flip it.")],
    flip: Some(&FLIPPED),
    ..oracle::STUDENT_OF_ELEMENTS
};
