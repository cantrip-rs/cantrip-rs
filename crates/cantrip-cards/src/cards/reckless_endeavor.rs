use cantrip_api::*;
use cantrip_mechanics::{choose, effects, tokens};
use cantrip_oracle as oracle;

/// "Roll two d12 and choose one result. Reckless Endeavor deals damage equal to that result to each creature. Then create a number of
/// Treasure tokens equal to the other result." (CR 706.2, 608.2d, 120.2): the two dice are one roll. Two results that are the same leave nothing to choose.
fn roll_and_choose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some([damage, treasures]) = choose::one_result_of_two_dice(g, item, 12)? else { return Ok(()) };
    g.end_sentence();
    effects::damage_each_creature(g, item, damage.max(0) as u32);
    g.end_sentence();
    tokens::create(g, you, &tokens::TREASURE, treasures.max(0) as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], roll_and_choose),
    ..oracle::RECKLESS_ENDEAVOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
