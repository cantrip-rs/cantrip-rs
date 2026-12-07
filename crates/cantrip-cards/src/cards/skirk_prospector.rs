use cantrip_api::*;
use cantrip_mechanics::behold;
use cantrip_oracle as oracle;

/// "Sacrifice a Goblin: Add {R}." A mana ability (CR 605.1a): no target, it adds mana, it is no loyalty ability. Any Goblin
/// you control may be sacrificed, this creature included (CR 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(sacrifice(1, behold::goblin), add_n(Mana::R, 1), "Sacrifice a Goblin: Add {R}.")],
    ..oracle::SKIRK_PROSPECTOR
};
