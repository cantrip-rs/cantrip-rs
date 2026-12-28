use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, statics, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Mill", "mill that many cards?", "Put any number of land cards from among them onto the battlefield tapped", "Mill", "Don't mill");

/// "This creature gets +10/+10 for each player who has lost the game." (CR 104.3, 613.4c): every player who has lost, however they
/// lost and whether or not before this entered (the rulings).
fn plus_ten_for_each_player_who_has_lost(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let lost = q.state().players.iter().filter(|p| p.lost).count() as i32;
    chars.power = chars.power.map(|v| v + 10 * lost);
    chars.toughness = chars.toughness.map(|v| v + 10 * lost);
}

/// "You may mill that many cards. Put any number of land cards from among them onto the battlefield tapped." (CR 701.17b, 701.17c,
/// 510.2): as many as the damage dealt, not offered with fewer cards in the library; the lands are among the cards this mill
/// moved, wherever they went.
fn may_mill_and_put_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let count = item.matched_damage_amount();
    if !effects::ask_may_mill(g, item, count as usize, &ASK)? {
        return Ok(());
    }
    let milled = g.mill(you, count);
    g.end_sentence();
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, milled, select::land_cards(select::ANY_NUMBER))?;
    let entering: Vec<(ObjectId, PlayerId, bool)> = chosen.into_iter().map(|card| (card, you, true)).collect();
    g.put_all_onto_battlefield_as(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, statics::itself, plus_ten_for_each_player_who_has_lost, "This creature gets +10/+10 for each player who has lost the game.")],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        may_mill_and_put_lands,
        "Whenever this creature deals combat damage to a player, you may mill that many cards. Put any number of land cards from among them onto the battlefield tapped.",
    )
    .damage_amount()],
    ..oracle::RAMPANT_FROGANTUA
};
