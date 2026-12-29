use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}{R}{W}, {T}"), effects::target_gains_double_strike, "{2}{R}{W}, {T}: Target creature gains double strike until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::SUNHOME_FORTRESS_OF_THE_LEGION
};
