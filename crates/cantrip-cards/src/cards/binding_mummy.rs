use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever another Zombie you control enters, you may tap target artifact or creature." (CR 603.6a, 603.5, 701.26a): a token
/// Zombie counts as well as a card. The target is chosen as the trigger goes on the stack; the "may" is asked as it resolves,
/// and only a yes taps it if it is still legal (`effects::you_may_tap_targets`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Zombie) }>),
        effects::you_may_tap_targets,
        "Whenever another Zombie you control enters, you may tap target artifact or creature.",
    )
    .targets(&[targets::ARTIFACT_OR_CREATURE])],
    ..oracle::BINDING_MUMMY
};
