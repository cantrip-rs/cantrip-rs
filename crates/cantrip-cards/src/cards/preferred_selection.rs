use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_mechanics::{choose, select, top_of_library};
use cantrip_oracle as oracle;

static PAY_QUESTION: Question = Question::new(
    "SacrificeAndPayToTakeACard",
    "sacrifice this enchantment and pay {2}{G}{G}?",
    "If you don't, put one of those cards on the bottom of your library",
    "Sacrifice and pay",
    "Don't pay",
);

/// "Look at the top two cards of your library. You may sacrifice this enchantment and pay {2}{G}{G}. If you do, put one of those
/// cards into your hand. If you don't, put one of those cards on the bottom of your library" (CR 701.20e, 118.12, 608.2d): the
/// sacrifice and the payment are one choice, made as the ability resolves, so the cards are looked at whatever is paid. The
/// player picks one card for the hand or for the bottom; the other stays on top. An empty library has nothing to look at.
fn look_at_two_take_one_or_bottom_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 2);
    if looked.is_empty() {
        return Ok(());
    }
    g.look_at(you, &looked);
    let paid = g.may_pay(g.item_asker(item, you), item.object, cost("{2}{G}{G}").and(SACRIFICE_THIS), &PAY_QUESTION)?;
    if paid {
        let chosen = choose::select(g, you, item.object, Purpose::PutIntoHand, looked, select::cards(select::exactly(1)))?;
        g.return_to_hand(&chosen);
    } else {
        let chosen = choose::select(g, you, item.object, Purpose::PutOnBottom, looked, select::cards(select::exactly(1)))?;
        g.put_into_library(&chosen, LibraryPlace::Bottom);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        look_at_two_take_one_or_bottom_one,
        "At the beginning of your upkeep, look at the top two cards of your library. You may sacrifice this enchantment and pay {2}{G}{G}. If you do, put one of those cards into your hand. If you don't, put one of those cards on the bottom of your library.",
    )],
    ..oracle::PREFERRED_SELECTION
};
