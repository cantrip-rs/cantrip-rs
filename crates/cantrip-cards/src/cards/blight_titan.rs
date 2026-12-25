use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature enters or attacks, mill two cards, then incubate X, where X is the number of creature cards in your
/// graveyard" (CR 701.17, 701.53a): the two cards are milled first, so X counts them too when they are creature cards (CR 608.2h,
/// the number is found as the ability resolves). An X of zero still makes the Incubator, with no counters on it.
fn mill_then_incubate_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.mill(you, 2);
    let x = creature_cards_in_graveyard(g, you) as i32;
    tokens::incubate(g, you, x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        mill_then_incubate_creatures,
        "Whenever this creature enters or attacks, mill two cards, then incubate X, where X is the number of creature cards in your graveyard.",
    )],
    ..oracle::BLIGHT_TITAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
