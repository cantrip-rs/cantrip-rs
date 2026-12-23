use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "RevealCreatureOrPlaneswalkerToHand",
    "reveal it and put it into your hand?",
    "Only a creature or planeswalker card can be taken. If you don't take it, it goes to the bottom of your library",
    "Reveal it",
    "Don't",
);

/// "{3}{G}: Look at the top card of your library. If it's a creature or planeswalker card, you may reveal it and put it into your hand.
/// If you don't put the card into your hand, put it on the bottom of your library." (CR 701.20e, 608.2c): asked whatever the card
/// is, so that the question tells the other players nothing; a card not taken, of any type, goes to the bottom unrevealed.
fn look_at_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let taken = library::look_at_top_may_take(g, item, &REVEAL, |g, top| {
        g.chars(top).is(CardType::Creature) || g.chars(top).is(CardType::Planeswalker)
    })?;
    if let Some((top, false)) = taken {
        g.put_into_library(&[top], LibraryPlace::Bottom);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{G}"),
        look_at_the_top_card,
        "{3}{G}: Look at the top card of your library. If it's a creature or planeswalker card, you may reveal it and put it into your hand. If you don't put the card into your hand, put it on the bottom of your library.",
    )],
    ..oracle::VIVIENS_GRIZZLY
};
