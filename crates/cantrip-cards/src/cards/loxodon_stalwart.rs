use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Vigilance",
    ],
    abilities: &[
        ability(
            cost("{W}"),
            effects::this_gets::<0, 1>,
            "{W}: This creature gets +0/+1 until end of turn.",
        ),
    ],
    ..oracle::LOXODON_STALWART
};
