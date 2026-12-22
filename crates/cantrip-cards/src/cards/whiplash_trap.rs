use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "If an opponent had two or more creatures enter the battlefield under their control this turn" (CR 118.9): only the
/// opponents' creatures count; the caster's own do not.
fn an_opponent_had_two_creatures_enter_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.state()
        .opponents_ever(asker.controller)
        .any(|opponent| history::creatures_entered_under_control_this_turn(q.history(), opponent) >= 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(2, 2)], effects::return_each_target_to_hand),
    ways: &[way(cost("{U}"), ZoneKind::Hand, "Pay {U}").condition(an_opponent_had_two_creatures_enter_this_turn)],
    ..oracle::WHIPLASH_TRAP
};
