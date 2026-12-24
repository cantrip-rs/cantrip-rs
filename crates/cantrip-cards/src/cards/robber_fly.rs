use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked, defending player discards all the cards in their hand, then draws that many cards."
fn defending_player_discards_hand_then_draws_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = g.defending_player(item.object) else { return Ok(()) };
    effects::player_discards_hand_then_draws_that_many(g, player);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        defending_player_discards_hand_then_draws_that_many,
        "Whenever this creature becomes blocked, defending player discards all the cards in their hand, then draws that many cards.",
    )],
    ..oracle::ROBBER_FLY
};
