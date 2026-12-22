use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}"),
        effects::this_can_attack_as_though_it_didnt_have_defender,
        "{1}{U}: This creature can attack this turn as though it didn't have defender.",
    )],
    ..oracle::RETURNED_PHALANX
};
