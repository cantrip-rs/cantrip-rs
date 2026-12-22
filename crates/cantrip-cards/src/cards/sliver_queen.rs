use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "{2}: Create a 1/1 colorless Sliver creature token." (CR 111.1, 602.1): one token per activation, under its controller.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}"), tokens::create_a_sliver, "{2}: Create a 1/1 colorless Sliver creature token.")],
    ..oracle::SLIVER_QUEEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::SLIVER];
