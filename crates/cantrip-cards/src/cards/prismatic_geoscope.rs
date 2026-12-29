use cantrip_api::*;
use cantrip_mechanics::{domain, mana};
use cantrip_oracle as oracle;

/// "Add X mana in any combination of colors, where X is the number of basic land types among lands you control" (CR 106.1a). X is
/// counted as the ability resolves, for the player activating it; with no basic land types nothing is added and nothing is asked.
fn add_per_domain_type(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let x = domain::count(g, asker.controller) as u32;
    mana::add_in_any_combination(g, asker, ColorSet(0b11111), x)
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add_by(add_per_domain_type), "Domain \u{2014} {T}: Add X mana in any combination of colors, where X is the number of basic land types among lands you control.")],
    ..oracle::PRISMATIC_GEOSCOPE
};
