use cantrip_api::*;
use cantrip_mechanics::{lands, regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_subtype_you_control::<{ lands::sub(Subtype::Forest) }>,
        "Uktabi Wildcats's power and toughness are each equal to the number of Forests you control.",
    )
    .lost_pt(0, 0)],
    abilities: &[ability(
        cost("{G}").and(sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Forest) }>)),
        regenerate::this_effect,
        "{G}, Sacrifice a Forest: Regenerate this creature.",
    )],
    ..oracle::UKTABI_WILDCATS
};
