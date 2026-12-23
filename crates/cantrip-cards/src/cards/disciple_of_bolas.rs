use cantrip_api::*;
use cantrip_mechanics::{history, sacrifice_one_of, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, sacrifice another creature. You gain X life and draw X cards, where X is that creature's power"
/// (CR 701.21a, 608.2h): the sacrifice is not optional, so the creature is chosen from the others you control as this resolves
/// (none, if there are none). X is its power as it last was on the battlefield, none if negative (the ruling).
fn sacrifice_another_creature_to_gain_life_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let others = g.permanents_of(you).into_iter().filter(|&id| id != item.object && g.chars(id).is(CardType::Creature)).collect();
    let Some(&card) = sacrifice_one_of(g, you, item.object, 1, others)?.objects().first() else { return Ok(()) };
    let x = history::power_of_sacrificed_permanent(g, card).max(0);
    g.gain_life(you, x);
    g.draw(you, x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        sacrifice_another_creature_to_gain_life_and_draw,
        "When this creature enters, sacrifice another creature. You gain X life and draw X cards, where X is that creature's power.",
    )],
    ..oracle::DISCIPLE_OF_BOLAS
};
