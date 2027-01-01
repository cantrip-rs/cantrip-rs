use cantrip_api::*;
use cantrip_mechanics::{choose, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "Exile any number of other nonland permanents you control until Abdel Adrian leaves the battlefield. Create a 1/1 white
/// Soldier creature token for each permanent exiled this way." (CR 608.2d, 610.3, 610.3b, 111.7): chosen as the ability
/// resolves and exiled together; nothing is exiled, and nothing asked, once Abdel Adrian has left (the ruling). A token
/// exiled counts though it never returns, and a merged permanent counts once (CR 731.2).
///
/// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text.
fn exile_any_number_and_make_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !is_live(g, item.object) {
        return Ok(());
    }
    let you = item.controller;
    let eligible: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&p| p != item.object).collect();
    let rule = select::cards(select::ANY_NUMBER).with(select::NONLAND);
    let chosen = choose::select(g, you, item.object, Purpose::Exile, eligible, rule)?;
    let exiled = g.exile_with(&chosen, g.linked(item), true);
    let permanents = g.permanents_left(&exiled).len() as u32;
    g.end_sentence();
    tokens::create(g, you, &tokens::SOLDIER, permanents)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_any_number_and_make_soldiers,
        "When Abdel Adrian enters, exile any number of other nonland permanents you control until Abdel Adrian leaves the battlefield. Create a 1/1 white Soldier creature token for each permanent exiled this way.",
    )],
    ..oracle::ABDEL_ADRIAN_GORIONS_WARD
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
