use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{G}"), effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample]).0 }>, "{G}: Target creature gains trample until end of turn.").targets(&[targets::CREATURE]),
    ],
    ..oracle::ELVISH_HERDER
};
