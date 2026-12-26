use cantrip_api::*;
use cantrip_mechanics::{flashback, library};
use cantrip_oracle as oracle;

/// "Exile the top card of each player's library. Until the end of your next turn, you may play those cards, and mana of any type can be
/// spent to cast those spells" (CR 406.3, 305.1, 609.4b): the cards leave together, face up, and each that reached exile may be played, a
/// land among them as a land.
fn exile_each_top_card_to_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let top = library::top_card_of_each_library(g);
    for card in g.exile_all(&top) {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, item.controller, PlayGrant { lands: true, any_type: true, expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_each_top_card_to_play),
    ways: &[flashback::way(cost("{2}{B}{R}"), "Flashback {2}{B}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::LIDLESS_GAZE
};
