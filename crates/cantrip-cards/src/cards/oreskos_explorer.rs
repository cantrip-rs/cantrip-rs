use cantrip_api::*;
use cantrip_mechanics::library::find_to_hand;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{lands_you_control, select};
use cantrip_oracle as oracle;

/// "Search your library for up to X Plains cards, where X is the number of players who control more lands than you. Reveal
/// those cards, put them into your hand, then shuffle." (CR 701.23, 701.20a): X is counted as the ability resolves; with X 0
/// the library is still searched and shuffled (the ruling). Plains is read through this card's words (CR 612.2).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mine = lands_you_control(g, you);
    let x = count_u32(g.state().apnap().filter(|&player| lands_you_control(g, player) > mine).count());
    let rule = select::cards(select::up_to(x)).with(select::subtype_card(Subtype::Plains)).called("Plains");
    find_to_hand(g, you, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        search,
        "When this creature enters, search your library for up to X Plains cards, where X is the number of players who control more lands than you. Reveal those cards, put them into your hand, then shuffle.",
    )],
    ..oracle::ORESKOS_EXPLORER
};
