use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Choose a card name, then reveal the top card of your library. If that card has the chosen name, sacrifice this artifact and draw
/// three cards." (CR 201.4, 701.20a, 701.21a, 121.1): the name is chosen before the card is seen; a card of another name stays on
/// top. A Lockbox that has left the battlefield can't be sacrificed, and the three cards are drawn all the same (CR 609.3).
fn name_then_reveal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(name) = effects::name_a_card(g, item, NameKind::ANY, None)? else { return Ok(()) };
    let Some(card) = g.state().library_cards(you).next() else { return Ok(()) };
    g.reveal(you, &[card]);
    g.end_sentence();
    if library::object_has_name(g, card, name) {
        effects::sacrifice_self(g, item)?;
        effects::draw(g, item, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}"),
        name_then_reveal,
        "{1}, {T}: Choose a card name, then reveal the top card of your library. If that card has the chosen name, sacrifice this artifact and draw three cards. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::DIVINERS_LOCKBOX
};
