use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_PLANESWALKER;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "You may discard any number of cards. If you do, draw that many cards and add that much {R}. Until end of turn, you don't lose
/// this mana as steps and phases end" (CR 701.9, 121.1, 106.1, 500.5): the controller chooses any number of cards of the hand, zero
/// included (CR 608.2d); they are discarded together, as many are drawn, and that many red mana is added and kept until the end of
/// the turn. With no card chosen nothing is drawn and no mana is added. The count is the cards actually discarded.
fn discard_any_number_draw_that_many_and_add_that_much_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand: Vec<ObjectId> = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::Discard, hand, select::cards(select::ANY_NUMBER))?;
    if chosen.is_empty() {
        return Ok(());
    }
    let discarded = g.discard_together(&chosen).len() as u32;
    g.draw(you, discarded);
    g.add_mana_until_end_of_turn(you, Mana::R, discarded);
    Ok(())
}

/// Trample comes from the Oracle keywords (CR 702.19). The trigger fires once for each player or planeswalker Neheb deals combat
/// damage to (CR 603.2c). It is no mana ability (CR 605.1b), but it can add mana, which its `produces_mana` says (CR 106.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_PLANESWALKER,
        discard_any_number_draw_that_many_and_add_that_much_red,
        "Whenever Neheb deals combat damage to a player or planeswalker, you may discard any number of cards. If you do, draw that many cards and add that much {R}. Until end of turn, you don't lose this mana as steps and phases end.",
    )
    .produces_mana()],
    ..oracle::NEHEB_DREADHORDE_CHAMPION
};
