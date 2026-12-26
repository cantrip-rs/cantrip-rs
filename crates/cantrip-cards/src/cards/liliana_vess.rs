use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, library, select, targets};
use cantrip_oracle as oracle;

/// −2: "Search your library for a card, then shuffle and put that card on top." (CR 701.23, 701.24b): any card, not shown to anyone.
fn tutor_to_the_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_top(g, item.controller, item.object, select::CARD, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::target_player_discards::<1>, "+1: Target player discards a card.").targets(&[targets::PLAYER]),
        ability(loyalty(-2), tutor_to_the_top, "\u{2212}2: Search your library for a card, then shuffle and put that card on top."),
        ability(
            loyalty(-8),
            graveyards::put_all_creature_cards_from_all_graveyards_onto_the_battlefield,
            "\u{2212}8: Put all creature cards from all graveyards onto the battlefield under your control.",
        ),
    ],
    ..oracle::LILIANA_VESS
};
