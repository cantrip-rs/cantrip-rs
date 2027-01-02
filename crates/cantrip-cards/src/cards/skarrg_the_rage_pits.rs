use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Add {C}." is the land's own mana ability (CR 605.1a); "{R}{G}, {T}: Target creature gets +1/+1 and gains trample until end of turn."
/// is the shared pump, one instruction (CR 611.2a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{R}{G}, {T}"),
            effects::target_creature_gets_and_gains_trample::<1, 1>,
            "{R}{G}, {T}: Target creature gets +1/+1 and gains trample until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::SKARRG_THE_RAGE_PITS
};
