use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{disturb, effects, triggers};
use cantrip_oracle as oracle;

/// Luminous Phantom: "Whenever another creature you control leaves the battlefield, you gain 1 life." Dying counts as leaving
/// (CR 700.4), so this is `triggers::ANOTHER_CREATURE_YOU_CONTROL_LEAVES` and not the "without dying" matcher. Flying is in the JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_LEAVES,
        effects::gain_one_life,
        "Whenever another creature you control leaves the battlefield, you gain 1 life.",
    )],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::LUMINOUS_PHANTOM
};

/// "Whenever another creature you control enters, you gain 1 life." (CR 603.2). Disturb {1}{W} casts Luminous Phantom from the graveyard.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        effects::gain_one_life,
        "Whenever another creature you control enters, you gain 1 life.",
    )],
    ways: &[disturb::way(cost("{1}{W}"), "Disturb {1}{W}")],
    back: Some(&BACK),
    ..oracle::LUNARCH_VETERAN
};
