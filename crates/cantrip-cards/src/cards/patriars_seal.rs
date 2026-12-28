use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Add one mana of any color." (CR 605.1a) and "{1}, {T}: Untap target legendary creature you control." (CR 115.1, 701.26b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(cost("{1}").and(TAP), effects::untap_targets, "{1}, {T}: Untap target legendary creature you control.")
            .targets(&[targets::LEGENDARY_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::PATRIARS_SEAL
};
