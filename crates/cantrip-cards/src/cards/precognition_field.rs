use cantrip_api::*;
use cantrip_mechanics::top_of_library;
use cantrip_oracle as oracle;

/// "{3}: Exile the top card of your library.": the card is exiled face up and is not played from there.
fn exile_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(&top) = top_of_library(g, item.controller, 1).first() {
        g.exile_all(&[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}"), exile_the_top_card, "{3}: Exile the top card of your library.")],
    // "You may look at the top card of your library any time" (CR 401.5), and "You may cast instant and sorcery spells from the top of
    // your library" (CR 601.3): "an instant or sorcery spell" is the card on top as the spell it would be, each face judged on its own
    // (CR 716.3a).
    play_rules: &[
        PlayRule::LookAtLibraryTop,
        PlayRule::LibraryTopSpells(
            |q: &dyn Query, _: &Asker, card: ObjectId| {
                let chars = q.chars(card);
                chars.is(CardType::Instant) || chars.is(CardType::Sorcery)
            },
            None,
        ),
    ],
    ..oracle::PRECOGNITION_FIELD
};
