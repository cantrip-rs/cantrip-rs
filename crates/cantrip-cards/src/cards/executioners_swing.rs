use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Target creature that dealt damage this turn" (CR 115.1, 120.2): any damage, to anything, combat or not. It is judged as the spell is
/// cast and again as it resolves (CR 608.2b).
fn creature_that_dealt_damage_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if history::dealt_damage_this_turn(q.history(), id))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_that_dealt_damage_this_turn)], effects::target_creature_gets::<-5, -5>),
    ..oracle::EXECUTIONERS_SWING
};
