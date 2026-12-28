use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control. Then if that creature has three or more +1/+1 counters on it, transform
/// Hadana's Climb." (CR 122.1, 608.2c): counted after the counter is put on.
fn counter_then_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::plus_one_counter_on_target(g, item)?;
    if g.obj(creature).counters(CounterKind::PlusOne) >= 3 {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

/// "Target creature you control gains flying and gets +X/+X until end of turn, where X is its power." (CR 608.2h, 107.1b, 613.6): the
/// power it has as the ability resolves, a negative one counting as 0.
fn flying_and_plus_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = targets::power_or_last_known(g, creature).max(0);
    instruction(g, |g| {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Flying);
        pump(g, item.object, creature, x, x);
    });
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            cost("{1}{G}{U}, {T}"),
            flying_and_plus_its_power,
            "{1}{G}{U}, {T}: Target creature you control gains flying and gets +X/+X until end of turn, where X is its power.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::WINGED_TEMPLE_OF_ORAZCA
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        counter_then_transform,
        "At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. Then if that creature has three or more +1/+1 counters on it, transform Hadana's Climb.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    back: Some(&BACK),
    ..oracle::HADANAS_CLIMB
};
