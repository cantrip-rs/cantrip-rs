use cantrip_api::*;
use cantrip_mechanics::{crew::crew, scavenge, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_is_greatest_mana_value_among_type_you_control::<{ CardType::Creature as u8 }>,
        "Dodgy Jalopy's power is equal to the greatest mana value among creatures you control.",
    )
    .lost_pt(0, 5)],
    abilities: &[
        crew(3, "Crew 3"),
        scavenge::ability(
            mana("{2}{G}"),
            "Scavenge {2}{G} ({2}{G}, Exile this card from your graveyard: Put a number of +1/+1 counters equal to this card's power on target creature. Scavenge only as a sorcery.)",
        ),
    ],
    ..oracle::DODGY_JALOPY
};
