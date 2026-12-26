use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, triggers};
use cantrip_oracle as oracle;

/// "Plains cards" (CR 205.3i): a card with the Plains subtype, Plains read through the words of this enchantment's text (CR 612).
fn plains_card(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let plains = q.words(choice.source).subtype(Subtype::Plains);
    Verdict::each(choice, |card| q.chars(card).has_subtype(plains))
}

const ANY_NUMBER_OF_PLAINS: Selection = Selection::of(select::ANY_NUMBER, &[select::part(&(plains_card as SelectFn), 0, "")]).called("Plains");

/// "When this enchantment enters, search your library for any number of Plains cards, exile them, then shuffle." (CR 701.23, 701.24.)
/// The cards found are exiled with this enchantment (CR 607.2a); the search may find none (CR 701.23b), and the shuffle happens either way.
fn search_for_plains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let found = library::search(g, player, player, item.object, SearchDestination::Exile, ANY_NUMBER_OF_PLAINS)?;
    g.exile_with(&found, g.linked(item), false);
    g.shuffle(player);
    Ok(())
}

/// "At the beginning of your upkeep, you may put a card you own exiled with this enchantment into your hand." (CR 603.2, 607.2a.)
/// Choosing none is the "may" (`select::up_to(1)`). A player who has taken control of this enchantment owns none of the cards its
/// first controller exiled with it, so nothing happens for them (the ruling).
fn put_an_exiled_card_into_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut exiled = g.exiled_with(g.linked(item));
    exiled.retain(|&card| g.obj(card).owner == you);
    let chosen = choose::select(g, you, item.object, Purpose::PutIntoHand, exiled, select::cards(select::up_to(1)))?;
    g.return_to_hand(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search_for_plains,
            "When this enchantment enters, search your library for any number of Plains cards, exile them, then shuffle.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            put_an_exiled_card_into_hand,
            "At the beginning of your upkeep, you may put a card you own exiled with this enchantment into your hand.",
        ),
    ],
    ..oracle::ENDLESS_HORIZONS
};
