use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{T}: Add one mana of any color.", the mana ability the creatures are given: the creature is its source (CR 113.7).
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    // "Creatures you control have ..." (CR 613.1f, layer 6): each creature's own ability, so its {T} waits out summoning
    // sickness (CR 302.6), and two Rites give a creature two abilities that one tap pays for only one of (the ruling).
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures,
        statics::grant_delayed_ability,
        "Creatures you control have \"{T}: Add one mana of any color.\"",
    )],
    ..oracle::CRYPTOLITH_RITE
};
