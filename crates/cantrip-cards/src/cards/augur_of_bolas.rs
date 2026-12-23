use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Look at the top three cards of your library. You may reveal an instant or sorcery card from among them and put it into your
/// hand. Put the rest on the bottom of your library in any order." (CR 401.4, 701.20): the player orders the cards that go to the bottom.
fn look_for_an_instant_or_sorcery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(
        g,
        item.controller,
        item.object,
        3,
        (0, 1),
        true,
        |c| c.is(CardType::Instant) || c.is(CardType::Sorcery),
        Rest::BottomChosen,
    )?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_for_an_instant_or_sorcery,
        "When this creature enters, look at the top three cards of your library. You may reveal an instant or sorcery card from among them and put it into your hand. Put the rest on the bottom of your library in any order.",
    )],
    ..oracle::AUGUR_OF_BOLAS
};
