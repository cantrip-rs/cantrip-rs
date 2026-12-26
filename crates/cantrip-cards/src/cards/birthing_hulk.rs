use cantrip_api::*;
use cantrip_mechanics::{devoid, regenerate, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_eldrazi_scions::<2>, "When this creature enters, create two 1/1 colorless Eldrazi Scion creature tokens. They have \"Sacrifice this token: Add {C}.\""),
        ability(cost("{1}{C}"), regenerate::this_effect, "{1}{C}: Regenerate this creature."),
    ],
    ..oracle::BIRTHING_HULK
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
