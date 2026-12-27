use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Pirate) }>),
        effects::gain_control_untap_haste_and_add_type_until_end_of_turn::<{ lands::sub(Subtype::Pirate) }>,
        "Whenever this creature or another Pirate you control enters, gain control of target creature until end of turn. Untap that creature. Until end of turn, it gains haste and becomes a Pirate in addition to its other types.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::COERCIVE_RECRUITER
};
