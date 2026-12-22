use cantrip_api::*;
use cantrip_mechanics::{library, select, tokens};
use cantrip_oracle as oracle;

/// "Create X 1/1 green Saproling creature tokens." (CR 107.3a, 111.1): X is the number announced as the spell was cast, and the
/// tokens are created as it resolves, under its controller; X of 0 creates none.
fn supply(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SAPROLING, u32::from(item.x))?;
    Ok(())
}

/// "Multicolored" (CR 105.2b): a card that is two or more colors. The colors are the card's as it is in the library.
fn multicolored_card(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).colors.0.count_ones() >= 2)
}

/// "Search your library for a multicolored card, reveal it, put it into your hand, then shuffle." (CR 701.23, 105.2b): up to one
/// such card is found, so the search may find nothing even when the library holds one; the library is shuffled either way.
fn demand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::Selection::new(select::up_to(1)).with(select::part(&(multicolored_card as SelectFn), 0, "")).called("multicolored");
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static SUPPLY: CardDef = CardDef {
    spell: spell(&[], supply),
    ..oracle::SUPPLY
};

pub static DEMAND: CardDef = CardDef {
    spell: spell(&[], demand),
    ..oracle::DEMAND
};

pub static CARD: CardDef = CardDef { split: Some((&SUPPLY, &DEMAND)), ..oracle::SUPPLY_DEMAND };

pub static EXTRA: &[&CardDef] = &[&SUPPLY, &DEMAND, &tokens::SAPROLING];
