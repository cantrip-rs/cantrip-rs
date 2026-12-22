use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, partner_with};
use cantrip_oracle as oracle;

/// Dualcast is an ability word (CR 207.2c): the second spell its controller casts each turn, counted from the turn's start whether
/// or not Alisaie was there, costs {2} less (CR 601.2f, 118.7a).
pub static CARD: CardDef = CardDef {
    abilities: &[partner_with!("Alphinaud Leveilleur", "Partner with Alphinaud Leveilleur (When this creature enters, target player may put Alphinaud Leveilleur into their hand from their library, then shuffle.)")],
    cost_changes: &[cost_reduction::second_spell_you_cast_each_turn_costs_less::<2>],
    ..oracle::ALISAIE_LEVEILLEUR
};
