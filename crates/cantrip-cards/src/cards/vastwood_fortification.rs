use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

/// Vastwood Thicket: "This land enters tapped." (CR 614.1c) and "{T}: Add {G}."
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::VASTWOOD_THICKET
};

/// "Put a +1/+1 counter on target creature." (CR 122.1a)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::plus_one_counters_on_target::<1>),
    back: Some(&BACK),
    ..oracle::VASTWOOD_FORTIFICATION
};
