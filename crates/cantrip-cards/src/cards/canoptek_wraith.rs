use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, triggers};
use cantrip_oracle as oracle;

static PAY_AND_SACRIFICE: Question = Question::new(
    "PayAndSacrificeToSearch",
    "pay {cost} and sacrifice {subject}?",
    "If you do, choose a land you control and search your library for up to two basic land cards with its name",
    "Pay {cost}",
    "Don't",
);

/// "You may pay {3} and sacrifice it. If you do, choose a land you control. Then search your library for up to two basic land cards which
/// have the same name as the chosen land, put them onto the battlefield tapped, then shuffle." (CR 118.12, 608.2d, 701.23): the payment
/// and the sacrifice are one choice, so a creature that is gone can't be paid with. The land is chosen as this resolves and is no target.
/// With no land to choose no card has its name: the library is still searched and shuffled (CR 101.3, 701.24).
fn may_pay_and_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !g.may_pay(g.item_asker(item, you), item.object, cost("{3}").and(SACRIFICE_THIS), &PAY_AND_SACRIFICE)? {
        return Ok(());
    }
    g.end_sentence();
    let lands: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    let rule = match choose::select(g, you, item.object, Purpose::Choose, lands, select::cards(select::exactly(1)).called("land"))?.first() {
        Some(&land) => select::basic_land_cards(select::up_to(2)).with(select::named(g.chars(land).card)),
        None => select::cards(select::up_to(0)),
    };
    library::find_to_battlefield(g, you, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Wraith Form — This creature can't be blocked." (CR 509.1b)
    keywords: Keywords::of(&[Keyword::CantBeBlocked]),
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        may_pay_and_search,
        "Transdimensional Scout \u{2014} When this creature deals combat damage to a player, you may pay {3} and sacrifice it. If you do, choose a land you control. Then search your library for up to two basic land cards which have the same name as the chosen land, put them onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::CANOPTEK_WRAITH
};
