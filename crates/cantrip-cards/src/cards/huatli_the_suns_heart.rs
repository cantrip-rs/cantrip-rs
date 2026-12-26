use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_toughness, statics};
use cantrip_oracle as oracle;

/// "−3: You gain life equal to the greatest toughness among creatures you control." (CR 119.3, 608.2h): read as it resolves; none
/// with no creature.
fn gain_greatest_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let life = greatest_toughness::among_creatures_you_control(g, item.controller).max(0);
    effects::gain_life(g, item, life)
}

/// "Each creature you control assigns combat damage equal to its toughness rather than its power." (CR 510.1a): only the damage it
/// assigns changes, never its power.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        loyalty(-3),
        gain_greatest_toughness,
        "\u{2212}3: You gain life equal to the greatest toughness among creatures you control.",
    )],
    damage_by_toughness: &[statics::creature_you_control],
    ..oracle::HUATLI_THE_SUNS_HEART
};
