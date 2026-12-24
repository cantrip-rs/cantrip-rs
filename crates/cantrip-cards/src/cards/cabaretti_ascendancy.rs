use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::library::look_at_top_may_take;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "RevealCreatureOrPlaneswalkerToHand",
    "reveal it and put it into your hand?",
    "Only a creature or planeswalker card is. If you don't, it stays on top of your library",
    "Reveal it",
    "Don't",
);

const BOTTOM: Question = Question::new(
    "PutTopOnBottom",
    "put it on the bottom of your library?",
    "If you don't, it stays on top of your library",
    "Bottom",
    "Stay on top",
);

/// "At the beginning of your upkeep, look at the top card of your library. If it's a creature or planeswalker card, you may reveal
/// it and put it into your hand. If you don't put the card into your hand, you may put it on the bottom of your library." (CR 701.20e,
/// 401.4): the card is looked at whatever it is, and the bottom is asked only when it is not in the hand.
fn look_at_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some((top, false)) = look_at_top_may_take(g, item, &REVEAL, |g, top| {
        g.chars(top).is(CardType::Creature) || g.chars(top).is(CardType::Planeswalker)
    })? && ask_may(g, item.controller, item.object, Purpose::Ask(&BOTTOM))?
    {
        g.put_into_library(&[top], LibraryPlace::Bottom);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        look_at_the_top_card,
        "At the beginning of your upkeep, look at the top card of your library. If it's a creature or planeswalker card, you may reveal it and put it into your hand. If you don't put the card into your hand, you may put it on the bottom of your library.",
    )],
    ..oracle::CABARETTI_ASCENDANCY
};
