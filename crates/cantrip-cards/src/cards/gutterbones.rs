use cantrip_api::*;
use cantrip_mechanics::{effects, history, mana, your_turn};
use cantrip_oracle as oracle;

/// "Activate only during your turn and only if an opponent lost life this turn" (CR 602.5b): both are asked as the ability
/// is activated, for its controller.
fn your_turn_and_an_opponent_lost_life(q: &dyn Query, asker: &Asker) -> bool {
    your_turn(q, asker) && history::an_opponent_lost_life_this_turn(q, asker.controller)
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[ability(cost("{1}{B}"), effects::return_this_to_hand, "{1}{B}: Return this card from your graveyard to your hand. Activate only during your turn and only if an opponent lost life this turn.")
        .from(ZoneKind::Graveyard)
        .condition(your_turn_and_an_opponent_lost_life)],
    ..oracle::GUTTERBONES
};
