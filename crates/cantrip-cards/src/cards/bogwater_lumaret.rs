use cantrip_api::*;
use cantrip_mechanics::effects::gain_one_life;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever this creature or another creature you control enters, you gain 1 life" (CR 603.6a, 700.7): this creature itself,
/// whatever it is as it enters, and tokens included.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::CREATURE }>),
        gain_one_life,
        "Whenever this creature or another creature you control enters, you gain 1 life.",
    )],
    ..oracle::BOGWATER_LUMARET
};
