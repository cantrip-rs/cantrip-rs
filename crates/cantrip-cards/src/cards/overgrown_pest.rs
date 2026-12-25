use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::select;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "A land or double-faced card": a land (CR 300.1), or a card with two faces (CR 712.1), as the card's own characteristics show.
fn land_or_double_faced_card(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| q.chars(id).is(CardType::Land) || q.double_faced(id))
}

const LAND_OR_DOUBLE_FACED_CARD: Selection =
    Selection::of(select::up_to(1), &[select::part(&(land_or_double_faced_card as SelectFn), 0, "")]).called("land or double-faced card");

/// "Look at the top five cards of your library. You may reveal a land or double-faced card from among them and put that card into
/// your hand. Put the rest on the bottom of your library in a random order." (CR 401.4, 701.20).
fn look_for_a_land_or_double_faced_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_select(g, item.controller, item.object, 5, LAND_OR_DOUBLE_FACED_CARD, true, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_for_a_land_or_double_faced_card,
        "When this creature enters, look at the top five cards of your library. You may reveal a land or double-faced card from among them and put that card into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::OVERGROWN_PEST
};
