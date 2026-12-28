use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Defending player loses 1 life for each card in their graveyard" (CR 508.5, 608.2h): counted as the ability resolves.
fn drain_for_the_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = g.defending_player(item.object) else { return Ok(()) };
    let cards = g.state().graveyard_cards(player).count() as i32;
    g.lose_life(player, cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
        drain_for_the_graveyard,
        "Whenever this creature attacks and isn't blocked, defending player loses 1 life for each card in their graveyard.",
    )],
    ..oracle::GUILTFEEDER
};
