use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Reach (This creature can block creatures with flying.)",
    ],
    abilities: &[
        block_allowance(1, "This creature can block an additional creature each combat."),
    ],
    ..oracle::SELESNYA_SAGITTARS
};
