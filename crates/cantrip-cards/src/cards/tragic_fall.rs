use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -3/-3 until end of turn. Hellbent — That creature gets -13/-13 until end of turn instead if you have no
/// cards in hand" (CR 402.1, 608.2c): the hand is read as the spell resolves; the first target gets one modifier or the other.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if cards_in_hand(g, item.controller) == 0 {
        effects::target_creature_gets::<-13, -13>(g, item)
    } else {
        effects::target_creature_gets::<-3, -3>(g, item)
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::TRAGIC_FALL };
