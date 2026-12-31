use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another Spirit you control enters, tap target creature an opponent controls." (CR 603.2, 115.1): the
/// target is chosen when the trigger goes on the stack. Flash and flying are keywords on the printed card.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Spirit) }>),
        effects::tap_targets,
        "Whenever this creature or another Spirit you control enters, tap target creature an opponent controls.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::NEBELGAST_HERALD
};
