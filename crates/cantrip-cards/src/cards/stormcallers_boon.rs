use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::CASCADE,
        ability(
            SACRIFICE_THIS,
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying]).0 }>,
            "Sacrifice this enchantment: Creatures you control gain flying until end of turn.",
        ),
    ],
    ..oracle::STORMCALLERS_BOON
};
