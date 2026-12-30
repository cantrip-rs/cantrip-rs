use cantrip_api::*;
use cantrip_mechanics::{effects, select, statics, triggers};
use cantrip_oracle as oracle;

/// "Greven gets +X/+0, where X is the amount of life you've lost this turn." (CR 119.3, 613.4c): the life lost, whatever was gained (the
/// ruling), by the player who controls Greven now.
fn life_you_have_lost(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let lost = q.history().life_lost(q.state().obj(source).controller) as i32;
    chars.power = chars.power.map(|v| v + lost);
}

/// "You may sacrifice another creature. If you do, you draw cards equal to that creature's power and you lose life equal to that
/// creature's toughness." (CR 118.12, 608.2h): both as it last was on the battlefield, a negative one counting as 0 (CR 107.1b).
fn may_sacrifice_another(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let left = effects::may_sacrifice(g, you, item.object, select::another_creature_permanents(select::up_to(1)))?;
    let Some(&creature) = left.permanents().first() else { return Ok(()) };
    let last = g.chars(creature);
    g.draw(you, last.power.unwrap_or(0).max(0) as u32);
    g.lose_life(you, last.toughness.unwrap_or(0).max(0));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        life_you_have_lost,
        "Greven gets +X/+0, where X is the amount of life you've lost this turn.",
    )],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_sacrifice_another,
        "Whenever Greven attacks, you may sacrifice another creature. If you do, you draw cards equal to that creature's power and you lose life equal to that creature's toughness.",
    )],
    ..oracle::GREVEN_PREDATOR_CAPTAIN
};
