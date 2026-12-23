use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "RevealLandToHand",
    "reveal it and put it into your hand?",
    "Only a land card can be taken",
    "Reveal it",
    "Don't",
);

/// "{T}: Look at the top card of your library. If it's a land card, you may reveal it and put it into your hand." (CR 701.20a): the
/// card is looked at whatever it is; a land card the player takes goes to the hand, and any other card, or one the player declines,
/// stays on top.
fn look_at_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_may_take(g, item, &REVEAL, |g, top| g.chars(top).is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        look_at_the_top_card,
        "{T}: Look at the top card of your library. If it's a land card, you may reveal it and put it into your hand.",
    )],
    ..oracle::DRYAD_GREENSEEKER
};
