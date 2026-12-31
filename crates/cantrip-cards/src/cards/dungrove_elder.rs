use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Dungrove Elder's power and toughness are each equal to the number of Forests you control." (CR 604.3, 613.4a): characteristic-
/// defining, so it applies in every zone. Eluge counts Islands the same way.
pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(
            Layer::PtDefine,
            lands::power_and_toughness_are_subtype_you_control::<{ lands::sub(Subtype::Forest) }>,
            "Dungrove Elder's power and toughness are each equal to the number of Forests you control.",
        )
        .lost_pt(0, 0),
    ],
    ..oracle::DUNGROVE_ELDER
};
