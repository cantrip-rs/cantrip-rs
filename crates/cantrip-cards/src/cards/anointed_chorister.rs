use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Lifelink (Damage dealt by this creature also causes you to gain that much life.)",
    ],
    abilities: &[
        ability(cost("{4}{W}"), effects::this_gets::<3, 3>, "{4}{W}: This creature gets +3/+3 until end of turn."),
    ],
    ..oracle::ANOINTED_CHORISTER
};
