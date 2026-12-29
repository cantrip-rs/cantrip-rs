use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{1}, {T}"),
            effects::target_creature_gains_protection_from_type::<{ CardType::Artifact as u8 }>,
            "{1}, {T}: Target creature gains protection from artifacts until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::TOWER_OF_THE_MAGISTRATE
};
