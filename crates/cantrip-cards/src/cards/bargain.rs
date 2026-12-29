use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent draws a card. You gain 7 life." (CR 121.1, 119.3): the opponent draws first, then you gain 7. A target
/// that is no longer legal makes the whole spell fizzle (CR 608.2b), so you gain nothing.
fn target_opponent_draws_and_you_gain_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(_) = targets::player(g, item, 0) else { return Ok(()) };
    effects::target_player_draws(g, item, 0, 1);
    effects::gain_life(g, item, 7)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], target_opponent_draws_and_you_gain_seven),
    ..oracle::BARGAIN
};
