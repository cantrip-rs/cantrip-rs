use cantrip_api::*;
use cantrip_mechanics::{bloodthirst::bloodthirst, effects, history};
use cantrip_oracle as oracle;

/// "Activate only if an opponent was dealt damage this turn" (CR 602.5b): combat damage or not, by any source, and to an opponent who
/// has left the game since too (CR 800.4i).
fn an_opponent_was_dealt_damage_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    history::damage_dealt_to_opponents_this_turn(q.history(), q.state(), asker.controller) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bloodthirst::<3>(),
        ability(
            cost("{R}{R}{R}"),
            effects::return_this_to_hand,
            "{R}{R}{R}: Return this card from your graveyard to your hand. Activate only if an opponent was dealt damage this turn.",
        )
        .from(ZoneKind::Graveyard)
        .condition(an_opponent_was_dealt_damage_this_turn),
    ],
    ..oracle::SKARRGAN_FIREBIRD
};
