use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}{G}{U}: Creatures you control gain shroud until end of turn." (CR 611.2c, 702.18)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}{U}"),
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Shroud]).0 }>,
        "{1}{G}{U}: Creatures you control gain shroud until end of turn. (They can't be the targets of spells or abilities.)",
    )],
    ..oracle::AERIE_MYSTICS
};
