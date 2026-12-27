use cantrip_api::*;
use cantrip_mechanics::{cleave, effects, lands, targets};
use cantrip_oracle as oracle;

/// "Parasitic Grasp deals 3 damage to target [Human] creature. You gain 3 life."
fn damage_three_and_gain_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_gain_life(g, item, 3, 3)
}

/// Cast for its cleave cost, the spell may target any creature (CR 702.148a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::Human) }>)], damage_three_and_gain_three),
    ways: &[cleave::way(mana("{1}{B}{B}"), "Cleave {1}{B}{B}").targets(&[targets::CREATURE])],
    ..oracle::PARASITIC_GRASP
};
