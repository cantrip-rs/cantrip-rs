use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Sacrifice this creature: ..." - no {T} in the cost, so the Kami can pay it tapped or the turn it came under its
/// controller's control (CR 302.6), at any time its controller has priority (CR 117.1b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, prevention::all_combat_damage_listed_first_this_turn, "Sacrifice this creature: Prevent all combat damage that would be dealt this turn.")],
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::KAMI_OF_FALSE_HOPE
};
