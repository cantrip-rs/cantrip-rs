use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another Pirate you control enters, tap up to one target creature. That creature doesn't untap
/// during its controller's untap step for as long as you control this creature." (CR 603.6a, 611.2b)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Pirate) }>),
        effects::tap_target_while_you_control_source,
        "Whenever this creature or another Pirate you control enters, tap up to one target creature. That creature doesn't untap during its controller's untap step for as long as you control this creature.",
    )
    .targets(&[targets::CREATURE.optional()])],
    ..oracle::MERCHANT_RAIDERS
};
