use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Roll a d20 and add the total mana value of those cards. 1—14 | Return those cards to your hand. 15+ | Return those cards to your
/// hand. You gain life equal to their total mana value." (CR 706.2, 202.3): the targets still legal (CR 608.2b), their mana values
/// read in the graveyard. With no target chosen the d20 is rolled and nothing is returned.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = targets::legal_objects(g, item);
    let total: i32 = cards.iter().map(|&card| g.mana_value(card) as i32).sum();
    let result = g.roll_die_modified(item.controller, 20, total).result;
    if result < 1 {
        return Ok(());
    }
    g.return_to_hand(&cards);
    if result >= 15 {
        g.gain_life(item.controller, total);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[up_to(2, targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD.filter)], effect),
    ..oracle::SONG_OF_INSPIRATION
};
