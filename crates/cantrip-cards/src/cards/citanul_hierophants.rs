use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, your_creatures};
use cantrip_oracle as oracle;

/// "Creatures you control have '{T}: Add {G}.'" (CR 613.1f, layer 6): a mana ability each of them is given, the creature
/// itself its source (CR 113.7); Citanul Hierophants is a creature too, so it has it while it is on the battlefield.
pub static CARD: CardDef = CardDef {
    delayed: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    statics: &[static_ability(
        Layer::Ability,
        your_creatures,
        grant_delayed_ability,
        "Creatures you control have \"{T}: Add {G}.\"",
    )],
    ..oracle::CITANUL_HIEROPHANTS
};
