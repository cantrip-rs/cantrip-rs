use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_TURNED_FACE_UP;
use cantrip_mechanics::{choose, disguise, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TURNED_FACE_UP,
        choose::may_tap_or_untap_its_target,
        "When this creature is turned face up, you may tap or untap target creature.",
    )
    .targets(&[targets::CREATURE])],
    ways: &[disguise::way(Cost::mana(mana("{W/U}{W/U}")), "Disguise {W/U}{W/U}")],
    labels: choose::TAP_OR_UNTAP,
    ..oracle::GRANITE_WITNESS
};
