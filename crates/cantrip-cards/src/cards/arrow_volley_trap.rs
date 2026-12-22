use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If four or more creatures are attacking" (CR 506.4): the attackers of every player, as they are now.
fn four_or_more_creatures_are_attacking(q: &dyn Query, _: &Asker) -> bool {
    q.state().attackers.len() >= 4
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE.between(0, 5)], effects::damage_divided_among_targets),
    divide: Some(Divide { total: 5, reads: None }),
    ways: &[way(cost("{1}{W}"), ZoneKind::Hand, "Pay {1}{W}").condition(four_or_more_creatures_are_attacking)],
    ..oracle::ARROW_VOLLEY_TRAP
};
