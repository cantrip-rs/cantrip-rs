use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(
            cost("{G/W}{G/W}"),
            effects::this_gets::<1, 1>,
            "{G/W}{G/W}: This creature gets +1/+1 until end of turn.",
        ),
    ],
    ..oracle::RUNE_CERVIN_RIDER
};
