use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Alliance: whenever another creature you control enters, you gain 1 life" (CR 603.2, 119.3): every such creature gives one trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        effects::gain_one_life,
        "Alliance \u{2014} Whenever another creature you control enters, you gain 1 life.",
    )],
    ..oracle::SOCIAL_CLIMBER
};
