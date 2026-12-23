use cantrip_api::*;
use cantrip_mechanics::{each_discards_a_card, hand, statics, triggers};
use cantrip_oracle as oracle;

/// "You and defending player each draw a card, then discard a card. Put two +1/+1 counters on Cait if you discarded the card with
/// the greatest mana value among those cards or tied for greatest" (CR 508.5, 121.2c, 101.4, 701.9): both draw, then choose in turn
/// order, and the two cards are discarded together. "Those cards" are the cards discarded, so you win the comparison if the defending
/// player discarded none and lose it if you did.
fn both_loot_and_compare(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let defending = g.defending_player(item.object);
    let players: Vec<PlayerId> = g.state().apnap().filter(|&p| p == item.controller || Some(p) == defending).collect();
    for &player in &players {
        g.draw(player, 1);
    }
    let discarded = each_discards_a_card(g, &players, item.object)?;
    // The mana values are those of the cards where they now are (CR 202.3); a card put into a hidden zone unrevealed has none
    // (CR 701.9c, `hand::discarded_chars`).
    let known: Vec<(PlayerId, u32)> =
        discarded.iter().filter(|&&c| hand::discarded_chars(&*g, c).is_some()).map(|&c| (g.state().obj(c).owner, g.mana_value(c))).collect();
    let greatest = known.iter().map(|&(_, value)| value).max();
    if known.iter().any(|&(owner, value)| owner == item.controller && Some(value) == greatest) {
        g.add_counters(item.object, CounterKind::PlusOne, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        both_loot_and_compare,
        "Whenever Cait attacks, you and defending player each draw a card, then discard a card. Put two +1/+1 counters on Cait if you discarded the card with the greatest mana value among those cards or tied for greatest.",
    )],
    statics: &[static_ability(Layer::Ability, statics::itself_during_your_turn, statics::have_indestructible, "During your turn, Cait has indestructible.")],
    ..oracle::CAIT_CAGE_BRAWLER
};
