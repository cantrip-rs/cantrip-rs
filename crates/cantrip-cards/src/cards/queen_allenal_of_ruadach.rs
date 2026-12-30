use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::replacements::{creature_tokens_under_your_control, plus_one};
use cantrip_mechanics::tokens::SOLDIER;
use cantrip_oracle as oracle;

/// "If one or more creature tokens would be created under your control, those tokens plus a 1/1 white Soldier creature token are
/// created instead." (CR 614.1a): one Soldier for the whole event (`replacements::plus_one`), created as the others are, so what
/// the effect says of them - tapped, attacking - says it of the Soldier too (the ruling).
fn plus_a_soldier(q: &dyn Query, me: &Asker, _: &TokenCreation) -> Vec<Plus> {
    vec![plus_one(q, me, &SOLDIER)]
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_creatures_you_control,
        "Queen Allenal of Ruadach's power and toughness are each equal to the number of creatures you control.",
    )
    .lost_pt(0, 0)],
    replacements: &[plus_tokens(
        creature_tokens_under_your_control,
        plus_a_soldier,
        "creates those tokens plus a 1/1 white Soldier creature token instead",
    )],
    ..oracle::QUEEN_ALLENAL_OF_RUADACH
};

pub static EXTRA: &[&CardDef] = &[&SOLDIER];
