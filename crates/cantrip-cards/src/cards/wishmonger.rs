use cantrip_api::*;
use cantrip_mechanics::{protection, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        protection::target_gains_from_color_of_its_controllers_choice,
        "{2}: Target creature gains protection from the color of its controller's choice until end of turn. Any player may activate this ability.",
    )
    .targets(&[targets::CREATURE])
    .any_player_may_activate()],
    ..oracle::WISHMONGER
};
