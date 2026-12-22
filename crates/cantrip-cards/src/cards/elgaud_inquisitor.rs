use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Lifelink (Damage dealt by this creature also causes you to gain that much life.)",
    ],
    abilities: &[
        triggered(THIS_DIES, tokens::create_a_white_flying_spirit, "When this creature dies, create a 1/1 white Spirit creature token with flying."),
    ],
    ..oracle::ELGAUD_INQUISITOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
