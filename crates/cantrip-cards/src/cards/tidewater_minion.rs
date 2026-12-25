use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{4}"),
            effects::this_loses_until_end_of_turn::<{ Keywords::of(&[Keyword::Defender]).0 }>,
            "{4}: This creature loses defender until end of turn.",
        ),
        ability(TAP, effects::untap_targets, "{T}: Untap target permanent.").targets(&[targets::PERMANENT]),
    ],
    ..oracle::TIDEWATER_MINION
};
