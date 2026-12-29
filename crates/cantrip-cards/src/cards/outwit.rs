use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// A spell on the stack that targets a player (CR 115.1): one of its targets is a player.
fn spell_that_targets_a_player(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::spell_with_a_target(q, t, |target| matches!(target, Target::Player(_)))
}

/// "Counter target spell that targets a player." (CR 701.6, 115.1, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(spell_that_targets_a_player)], effects::counter_first_target),
    ..oracle::OUTWIT
};
