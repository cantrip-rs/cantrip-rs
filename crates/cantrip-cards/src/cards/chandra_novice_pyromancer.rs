use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "+1: Elementals you control get +2/+0 until end of turn." The Elementals there as it resolves (CR 611.2c), noncreature ones among them.
fn elementals_get_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::subtype_you_control_get(g, item, Subtype::Elemental, 2, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), elementals_get_two, "+1: Elementals you control get +2/+0 until end of turn."),
        ability(loyalty(-1), effects::add_mana_of_kind::<{ Mana::R as u8 }, 2>, "\u{2212}1: Add {R}{R}.").produces_mana(),
        ability(loyalty(-2), effects::damage_first_target::<2>, "\u{2212}2: Chandra deals 2 damage to any target.").targets(&[targets::ANY]),
    ],
    ..oracle::CHANDRA_NOVICE_PYROMANCER
};
