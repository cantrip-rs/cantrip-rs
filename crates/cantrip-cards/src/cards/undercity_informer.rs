use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Target player reveals cards from the top of their library until they reveal a land card, then puts those cards into their
/// graveyard" (CR 701.20a, 400.3, 608.2b): nothing if the player is no longer a legal target. With no land card the whole library
/// goes (the ruling).
fn reveal_until_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        library::reveal_until_a_land_into_graveyard(g, &[player]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::creature)),
        reveal_until_a_land,
        "{1}, Sacrifice a creature: Target player reveals cards from the top of their library until they reveal a land card, then puts those cards into their graveyard.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::UNDERCITY_INFORMER
};
