use cantrip_api::*;
use cantrip_mechanics::{discard_at_random, targets};
use cantrip_oracle as oracle;

/// "{X}{B}, {T}, Discard two cards: Target player discards X cards at random." (CR 107.3a, 701.9b, 608.2c): X is the number announced;
/// a hand with fewer than X cards loses all of them, and nothing is chosen at random from an empty hand.
fn discard_x_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    discard_at_random(g, player, item.x as usize);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{B}").and(TAP).and(discard_cards(2)),
        discard_x_at_random,
        "{X}{B}, {T}, Discard two cards: Target player discards X cards at random.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::GREEL_MIND_RAKER
};
