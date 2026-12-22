use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If exactly one creature is attacking" (CR 506.4): the attackers of every player, as they are now; a creature that has
/// left combat is no longer among them.
fn exactly_one_creature_is_attacking(q: &dyn Query, _: &Asker) -> bool {
    q.state().attackers.len() == 1
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE_WITHOUT_FLYING], effects::destroy_first_target),
    ways: &[way(cost("{W}"), ZoneKind::Hand, "Pay {W}").condition(exactly_one_creature_is_attacking)],
    ..oracle::PITFALL_TRAP
};
