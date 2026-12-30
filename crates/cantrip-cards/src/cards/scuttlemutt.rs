use cantrip_api::*;
use cantrip_mechanics::{target_creature_becomes_chosen_colors, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(TAP, target_creature_becomes_chosen_colors, "{T}: Target creature becomes the color or colors of your choice until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    labels: &["White", "Blue", "Black", "Red", "Green"],
    ..oracle::SCUTTLEMUTT
};
