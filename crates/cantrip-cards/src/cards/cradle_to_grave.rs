use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Target nonblack creature that entered this turn" (CR 115.1, 105.2): a creature that entered the battlefield this turn and has stayed
/// there since; one that left and came back is a new object that entered as it came back (CR 400.7).
fn nonblack_creature_that_entered_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::NONBLACK_CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if history::entered_this_turn(q.history(), id))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonblack_creature_that_entered_this_turn)], effects::destroy_first_target),
    ..oracle::CRADLE_TO_GRAVE
};
