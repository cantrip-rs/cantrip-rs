use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "You may choose not to untap Hivis during your untap step." (CR 502.3)
    may_not_untap: true,
    abilities: &[ability(
        TAP,
        effects::gain_control_of_target_while_you_control_source_and_it_is_tapped,
        "{T}: Gain control of target Dragon for as long as you control Hivis and Hivis remains tapped.",
    )
    .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Dragon) }>)])],
    ..oracle::HIVIS_OF_THE_SCALE
};
