use cantrip_api::*;
use cantrip_mechanics::{lands, morph, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap two untapped Elves you control: Add one mana of any color." (CR 605.1a, 118.3): a mana ability, since it adds mana and
/// targets nothing. The two Elves are the cost, not {T} on this creature, so summoning sickness does not stop it. Morph {G}
/// (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{G}")), "Morph {G}")],
    abilities: &[mana_ability(
        tap_untapped(2, untapped_subtype_you_control::<{ lands::sub(Subtype::Elf) }>),
        add_any_color(1),
        "Tap two untapped Elves you control: Add one mana of any color.",
    )],
    ..oracle::BIRCHLORE_RANGERS
};
