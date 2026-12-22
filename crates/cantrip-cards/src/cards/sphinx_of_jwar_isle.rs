use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    play_rules: &[PlayRule::LookAtLibraryTop],
    ..oracle::SPHINX_OF_JWAR_ISLE
};
