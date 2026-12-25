use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, incubate X, where X is its power" (CR 608.2h, 113.7a): its power as it last existed on the
/// battlefield (`power_or_last_known`), none for a power of 0 or less (CR 107.1b). An X of 0 still makes an Incubator with no
/// counters (CR 701.53a). The Incubator goes to the controller the creature had as it died.
fn incubate_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = targets::power_or_last_known(g, item.object).max(0);
    tokens::incubate(g, item.controller, x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{R}"), effects::this_gets::<1, 0>, "{1}{R}: This creature gets +1/+0 until end of turn."),
        triggered(triggers::THIS_DIES, incubate_its_power, "When this creature dies, incubate X, where X is its power."),
    ],
    ..oracle::FURNACE_GREMLIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
