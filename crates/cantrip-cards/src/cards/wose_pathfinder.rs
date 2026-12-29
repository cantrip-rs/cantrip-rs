use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            cost("{6}{G}, {T}"),
            effects::target_creature_gets_and_gains_trample::<3, 3>,
            "{6}{G}, {T}: Another target creature gets +3/+3 and gains trample until end of turn.",
        )
        .targets(&[targets::OTHER_CREATURE]),
    ],
    ..oracle::WOSE_PATHFINDER
};
