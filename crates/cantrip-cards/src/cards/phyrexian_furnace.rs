use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile the bottom card of target player's graveyard" (CR 406.2, 404.2): the card that has been there longest as the ability resolves,
/// each card put into a graveyard going on top of it, and the owner of cards put there together ordering them (CR 404.3,
/// `reads_graveyard_order`). An empty graveyard has none, and nothing is exiled (CR 609.3).
fn exile_the_bottom_card_of_target_players_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let bottom = g.state().graveyard_cards(player).next();
    if let Some(card) = bottom {
        g.exile(card);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, exile_the_bottom_card_of_target_players_graveyard, "{T}: Exile the bottom card of target player's graveyard.")
            .targets(&[targets::PLAYER]),
        ability(
            cost("{1}").and(SACRIFICE_THIS),
            effects::exile_first_target_then_draw_a_card,
            "{1}, Sacrifice this artifact: Exile target card from a graveyard. Draw a card.",
        )
        .targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    reads_graveyard_order: true,
    ..oracle::PHYREXIAN_FURNACE
};
