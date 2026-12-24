use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, each opponent loses X life, where X is the amount of life you gained this turn." X is
/// counted once, as the ability resolves (CR 608.2h), every gain this turn counted, the 1 life from each combat hit included.
fn each_opponent_loses_the_life_you_gained(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.history().life_gained(item.controller) as i32;
    g.each_opponent_loses_life(item.controller, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            effects::gain_one_life,
            "Whenever a creature you control deals combat damage to a player, you gain 1 life.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            each_opponent_loses_the_life_you_gained,
            "At the beginning of your end step, each opponent loses X life, where X is the amount of life you gained this turn.",
        ),
    ],
    ..oracle::DEFILING_DAEMOGOTH
};
