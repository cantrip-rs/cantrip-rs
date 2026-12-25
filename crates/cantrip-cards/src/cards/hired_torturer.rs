use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent loses 2 life, then reveals a card at random from their hand." (CR 119.3, 701.9b, 701.20a): in that order
/// (CR 608.2c); the card stays in the hand, and an opponent with no cards in hand only loses the life.
fn lose_2_then_reveal_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_loses_life::<2>(g, item)?;
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let shown = cards_at_random_from_hand(g, player, 1);
    g.reveal(player, &shown);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{B}").and(TAP),
        lose_2_then_reveal_at_random,
        "{3}{B}, {T}: Target opponent loses 2 life, then reveals a card at random from their hand.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::HIRED_TORTURER
};
