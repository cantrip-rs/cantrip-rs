use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "Lands you control have \"{T}: Add one mana of any color.\"" (CR 613.1f, layer 6): the same grant Chromatic Lantern and Wrenn and
/// Realmbreaker print. The land is the ability's source (CR 113.7), and its controller taps it for the mana (CR 605.1a).
pub static BACK: CardDef = CardDef {
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_lands,
        statics::grant_delayed_ability,
        "Lands you control have \"{T}: Add one mana of any color.\"",
    )],
    ..oracle::MYSTIC_MONSTROSITY
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(cost("{1}").and(TAP), add_any_color(1), "{1}, {T}: Add one mana of any color."),
        ability(cost("{5}").and(TAP), effects::transform_self, "{5}, {T}: Transform this artifact."),
    ],
    back: Some(&BACK),
    ..oracle::MYSTIC_SKULL
};
