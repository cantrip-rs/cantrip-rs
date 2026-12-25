use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{U}"), effects::untap_targets, "{2}{U}: Untap target artifact.")
        .targets(&[targets::ARTIFACT])],
    ..oracle::FILIGREE_SAGES
};
