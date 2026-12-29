use cantrip_api::*;
use cantrip_mechanics::{devoid, library, triggers};
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "RevealCreatureToHand",
    "reveal it and put it into your hand?",
    "Only a creature card is. If you don't, you may put it into your graveyard instead",
    "Reveal it",
    "Don't",
);

/// "Look at the top card of your library. If it's a creature card, you may reveal it and put it into your hand. If you don't put the
/// card into your hand, you may put it into your graveyard." (CR 701.20a.)
fn look_at_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_may_take_else_bin(g, item, &REVEAL, |g, top| g.chars(top).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::LANDFALL,
        look_at_the_top_card,
        "Landfall \u{2014} Whenever a land you control enters, look at the top card of your library. If it's a creature card, you may reveal it and put it into your hand. If you don't put the card into your hand, you may put it into your graveyard.",
    )],
    ..oracle::TERRITORY_CULLER
};
