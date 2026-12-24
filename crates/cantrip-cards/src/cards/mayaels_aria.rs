use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You control a creature with power N or greater" (CR 109.4, 208.1): a creature you control whose power, as the layers make
/// it now (CR 613), is N or more. Read as each step of the ability reaches its "if".
fn you_control_creature_with_power_at_least(g: &mut dyn Game, player: PlayerId, least: i32) -> bool {
    g.permanents_of(player).into_iter().any(|id| {
        let chars = g.chars(id);
        chars.is(CardType::Creature) && chars.power.is_some_and(|power| power >= least)
    })
}

/// "At the beginning of your upkeep, put a +1/+1 counter on each creature you control if you control a creature with power 5 or
/// greater. Then you gain 10 life if you control a creature with power 10 or greater. Then you win the game if you control a
/// creature with power 20 or greater." (CR 603.2, 608.2): one trigger, three steps in order. Each "if" is checked when its step is
/// reached, after the steps before it (CR 608.2c), so the counters from the first step can make the second check pass.
fn aria_steps(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.controller;
    if you_control_creature_with_power_at_least(g, me, 5) {
        effects::counters_on_creatures_you_control(g, me, CounterKind::PlusOne, 1);
    }
    if you_control_creature_with_power_at_least(g, me, 10) {
        g.gain_life(me, 10);
    }
    if you_control_creature_with_power_at_least(g, me, 20) {
        g.win_game(me);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        aria_steps,
        "At the beginning of your upkeep, put a +1/+1 counter on each creature you control if you control a creature with power 5 or greater. Then you gain 10 life if you control a creature with power 10 or greater. Then you win the game if you control a creature with power 20 or greater.",
    )],
    ..oracle::MAYAELS_ARIA
};
