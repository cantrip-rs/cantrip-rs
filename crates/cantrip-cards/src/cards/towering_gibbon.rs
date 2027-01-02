use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Towering Gibbon's power is equal to the greatest mana value among creatures you control." (CR 604.3, 202.3, layer 7a): a
/// characteristic-defining ability, the Gibbon (mana value 4) among the creatures counted. Reach is a core keyword.
pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_is_greatest_mana_value_among_type_you_control::<{ CardType::Creature as u8 }>,
        "Towering Gibbon's power is equal to the greatest mana value among creatures you control.",
    )
    .lost_pt(0, 4)],
    ..oracle::TOWERING_GIBBON
};
