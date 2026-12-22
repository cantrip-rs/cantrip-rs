use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
        SACRIFICE_THIS,
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>,
        "Sacrifice this creature: Creatures you control gain indestructible until end of turn.",
    ),
    ],
    ..oracle::DAUNTLESS_ESCORT
};
