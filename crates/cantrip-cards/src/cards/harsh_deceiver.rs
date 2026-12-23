use cantrip_api::*;
use cantrip_mechanics::{library, pump, top_of_library};
use cantrip_oracle as oracle;

/// "{2}: Reveal the top card of your library. If it's a land card, untap this creature and it gets +1/+1 until end of turn.
/// Activate only once each turn." (CR 701.20a, 611.2a): revealing moves nothing, so the card stays on top.
fn reveal_top_card_and_untap_and_pump_if_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let top = top_of_library(g, item.controller, 1);
    g.reveal(item.controller, &top);
    if top.first().is_some_and(|&card| g.chars(card).is(CardType::Land)) {
        instruction(g, |g| {
            g.untap(item.object);
            pump(g, item.object, item.object, 1, 1);
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}"), library::look_at_your_top_card, "{1}: Look at the top card of your library."),
        ability(
            cost("{2}"),
            reveal_top_card_and_untap_and_pump_if_land,
            "{2}: Reveal the top card of your library. If it's a land card, untap this creature and it gets +1/+1 until end of turn. Activate only once each turn.",
        )
        .once_each_turn(),
    ],
    ..oracle::HARSH_DECEIVER
};
