use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Activate only if you control a Swamp" (CR 602.5b), on a mana ability (CR 605.1a): read through the layers each time the ability is
/// offered, so any permanent of the land type counts, and only the controller's own.
fn control_a_swamp(q: &dyn Query, asker: &Asker) -> bool {
    lands::controls_land_type(q, asker.controller, q.words(asker.source).subtype(Subtype::Swamp))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP, add_one_of(&[Color::Black, Color::Green]), "{T}: Add {B} or {G}. Activate only if you control a Swamp.")
            .condition(control_a_swamp),
    ],
    ..oracle::TAINTED_WOOD
};
