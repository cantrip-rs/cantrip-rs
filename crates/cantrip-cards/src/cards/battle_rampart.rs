use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
        cost("{T}"),
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
        "{T}: Target creature gains haste until end of turn.",
    )
    .targets(&[targets::CREATURE]),
    ],
    ..oracle::BATTLE_RAMPART
};
