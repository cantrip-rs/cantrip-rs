use cantrip_api::*;
use cantrip_mechanics::{protection, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{W}{W}, {Q}"),
        protection::target_gains_from_color_of_its_controllers_choice,
        "{2}{W}{W}, {Q}: Target creature gains protection from the color of its controller's choice until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::PALE_WAYFARER
};
