use cantrip_api::*;
use cantrip_mechanics::{adapt, effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "BasePowerAndToughness",
    "have another target creature you control become X/X until end of turn?",
    "X is this creature's power",
    "Yes",
    "No",
);

/// "You may have the base power and toughness of another target creature you control become X/X until end of turn, where X is this
/// creature's power" (CR 608.2d, 613.4b, 611.2a): asked as it resolves; X is this creature's power as it resolves (CR 608.2h), a power
/// below zero as it is (CR 107.1b). The setting lasts until end of turn, and counters and +X/+X still apply on top of it.
fn may_base_pt_x_x_where_x_is_this_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let x = targets::power_or_last_known(g, item.object);
    g.add_effect(item.object, creature, EffectKind::SetPt(x, x), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            may_base_pt_x_x_where_x_is_this_power,
            "Whenever this creature attacks, you may have the base power and toughness of another target creature you control become X/X until end of turn, where X is this creature's power.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
        ability(cost("{3}{G}{U}"), adapt::adapt_this::<3>, "{3}{G}{U}: Adapt 3."),
    ],
    ..oracle::UNRULY_KRASIS
};
