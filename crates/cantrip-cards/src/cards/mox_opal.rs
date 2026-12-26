use cantrip_api::*;
use cantrip_mechanics::metalcraft;
use cantrip_oracle as oracle;

/// "Activate only if you control three or more artifacts" (CR 602.5b) is a restriction on activating, not on having: the ability is
/// on the Mox whatever the count.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_any_color(1), "Metalcraft \u{2014} {T}: Add one mana of any color. Activate only if you control three or more artifacts.")
        .condition(metalcraft)],
    ..oracle::MOX_OPAL
};
