use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If defending player is poisoned" (CR 603.4): the defending player (CR 508.5) has at least one poison counter. It is checked when
/// the attack trigger would go on the stack and again as it resolves.
fn defending_player_is_poisoned(q: &dyn Query, asker: &Asker) -> bool {
    q.defending_player(asker.source).is_some_and(|player| q.state().player(player).poison() > 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::pump_self::<1, 1>,
        "Whenever this creature attacks, if defending player is poisoned, it gets +1/+1 until end of turn.",
    )
    .condition(defending_player_is_poisoned)],
    ..oracle::SEPTIC_RATS
};
