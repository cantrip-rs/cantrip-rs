use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player mills X cards, where X is the number of cards in that player's graveyard." (CR 701.17a, 608.2h): X is counted as
/// the ability resolves, from the target's graveyard alone, and the target mills that many, or as many as it has.
fn target_player_mills_as_many_as_are_in_their_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let x = g.state().graveyard_cards(player).count() as u32;
    g.mill(player, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}").and(TAP),
        target_player_mills_as_many_as_are_in_their_graveyard,
        "{5}, {T}: Target player mills X cards, where X is the number of cards in that player's graveyard.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::KEENING_STONE
};
