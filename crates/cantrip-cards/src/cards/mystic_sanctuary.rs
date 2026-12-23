use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_UNTAPPED,
        effects::may_put_first_target_on_top_of_library,
        "When this land enters untapped, you may put target instant or sorcery card from your graveyard on top of your library.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])],
    // "This land enters tapped unless you control three or more other Islands." (CR 614.1d, 614.12)
    enters: Some(lands::enters_tapped_unless_you_control_three_or_more_other::<{ lands::sub(Subtype::Island) }>),
    ..oracle::MYSTIC_SANCTUARY
};
