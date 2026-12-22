use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::damage_first_target::<1>, "When this land enters, it deals 1 damage to target player or planeswalker.")
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
    ],
    ..oracle::SUNSCORCHED_DESERT
};
