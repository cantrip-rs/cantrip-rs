use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "When this creature dies, it deals damage equal to its power to target creature an opponent controls." Its power is the one it
/// last had on the battlefield, pumps included (CR 113.7a, 608.2h), since it is gone when this resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{R}"), effects::this_gets::<1, 0>, "{1}{R}: This creature gets +1/+0 until end of turn."),
        triggered(THIS_DIES, effects::this_deals_damage_equal_to_its_power_to_first_target, "When this creature dies, it deals damage equal to its power to target creature an opponent controls.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::GOBLIN_FIRELEAPER
};
