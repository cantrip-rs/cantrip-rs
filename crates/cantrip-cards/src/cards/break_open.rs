use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target face-down creature an opponent controls" (CR 115.1, 708.2): a face-down permanent is a 2/2 creature, and it must be one
/// the spell's controller does not control.
fn face_down_creature_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.obj(id).face_down && q.chars(id).is(CardType::Creature) && q.controller(id) != asker.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(face_down_creature_an_opponent_controls)], effects::turn_first_target_face_up),
    ..oracle::BREAK_OPEN
};
