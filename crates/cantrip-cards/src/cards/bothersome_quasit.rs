use cantrip_api::*;
use cantrip_mechanics::{goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Goaded creatures your opponents control can't block" (CR 509.1b): whoever goads them, and whatever does it - a spell, an ability or
/// an Aura. A rule about them, not an ability they have, so one that loses its abilities still can't block.
fn goaded_creatures_your_opponents_control_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    q.controller(blocker) == q.controller(source) || q.goaders(blocker).is_empty()
}

pub static CARD: CardDef = CardDef {
    block_rules: &[goaded_creatures_your_opponents_control_cant_block],
    abilities: &[triggered(triggers::NONCREATURE_SPELL_YOU_CAST, goad::goad_first_target, "Whenever you cast a noncreature spell, goad target creature an opponent controls.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::BOTHERSOME_QUASIT
};
