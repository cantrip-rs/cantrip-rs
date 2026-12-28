use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, each opponent gets a number of rad counters equal to its power." (CR 122.1i, 608.2h, 101.4): the power
/// it had as it last was on the battlefield (the ruling), none for 0 or less, to every opponent at once.
fn each_opponent_gets_rad_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = targets::power_or_last_known(g, item.object).max(0) as u32;
    let gifts: Vec<(PlayerId, u32)> =
        g.state().apnap().filter(|&p| g.state().opponents(item.controller).any(|o| o == p)).map(|p| (p, power)).collect();
    g.give_rad_together(&gifts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::ANOTHER_CREATURE_YOU_CONTROL_DIES, effects::plus_one_counter_on_this, "Whenever another creature you control dies, put a +1/+1 counter on this creature."),
        triggered(
            triggers::THIS_DIES,
            each_opponent_gets_rad_equal_to_its_power,
            "When this creature dies, each opponent gets a number of rad counters equal to its power.",
        ),
    ],
    ..oracle::FERAL_GHOUL
};
