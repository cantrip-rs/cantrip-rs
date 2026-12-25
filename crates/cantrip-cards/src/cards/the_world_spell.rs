use cantrip_api::*;
use cantrip_mechanics::{hand, library, select::{self, part}, targets};
use cantrip_oracle as oracle;

/// "A non-Saga permanent card": a permanent card (CR 110.4a) that is not a Saga, each card's own.
fn non_saga_permanent_card(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        targets::is_permanent_card(&chars) && !chars.has_subtype(Subtype::Saga)
    })
}

/// I and II: "Look at the top seven cards of your library. You may reveal a non-Saga permanent card from among them and put it into
/// your hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 701.20e, 401.4): only its controller
/// sees the seven, and only the card taken is revealed; none if the player takes none, and the rest on the bottom in a random order whatever is chosen.
fn look_at_top_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(part(&(non_saga_permanent_card as SelectFn), 0, "")).called("non-Saga permanent card");
    library::look_at_top_select(g, item.controller, item.object, 7, rule, true, library::Rest::BottomRandom)?;
    Ok(())
}

/// III: "Put up to two non-Saga permanent cards from your hand onto the battlefield." (CR 608.2d): chosen together from the
/// whole hand, none if there are none to choose.
fn put_up_to_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(2)).with(part(&(non_saga_permanent_card as SelectFn), 0, "")).called("non-Saga permanent card");
    hand::may_put_up_to_onto_battlefield(g, item.controller, item.object, rule)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, look_at_top_seven, "I \u{2014} Look at the top seven cards of your library. You may reveal a non-Saga permanent card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        chapter(2, look_at_top_seven, "II \u{2014} Look at the top seven cards of your library. You may reveal a non-Saga permanent card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        chapter(3, put_up_to_two, "III \u{2014} Put up to two non-Saga permanent cards from your hand onto the battlefield."),
    ],
    ..oracle::THE_WORLD_SPELL
};
