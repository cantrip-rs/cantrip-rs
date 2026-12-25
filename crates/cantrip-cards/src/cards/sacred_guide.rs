use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal a white card. Put that card into your hand and exile all other
/// cards revealed this way" (CR 701.20). The sacrifice is paid first, so only the library matters here. "White" is read through
/// the source's words, so a text-changing effect that changes it changes the card sought (CR 612).
fn reveal_until_a_white_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let white = g.words(item.object).color(Color::White);
    library::reveal_until_to_hand_rest_exiled(g, item.controller, &|q, card| q.chars(card).colors.has(white));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(SACRIFICE_THIS),
        reveal_until_a_white_card,
        "{1}{W}, Sacrifice this creature: Reveal cards from the top of your library until you reveal a white card. Put that card into your hand and exile all other cards revealed this way.",
    )],
    ..oracle::SACRED_GUIDE
};
