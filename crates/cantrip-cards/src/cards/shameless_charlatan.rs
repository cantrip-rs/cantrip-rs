use cantrip_api::*;
use cantrip_mechanics::{copy, statics, targets};
use cantrip_oracle as oracle;

/// "This creature becomes a copy of another target creature" (CR 707.2), for good (CR 611.2a): it still has this ability while it is a
/// commander its owner's Background gives it to, being given in layer 6 and no part of the copy.
fn become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::this_becomes_a_copy_of_target(g, item, |copied| copied, Duration::Indefinite)
}

/// The ability is each commander's own, so its controller activates it.
pub static CARD: CardDef = CardDef {
    delayed: &[ability(cost("{2}{U}"), become_a_copy, "{2}{U}: This creature becomes a copy of another target creature.").targets(&[targets::OTHER_CREATURE])],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"{2}{U}: This creature becomes a copy of another target creature.\"",
    )],
    ..oracle::SHAMELESS_CHARLATAN
};
