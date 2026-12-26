use cantrip_api::*;
use cantrip_mechanics::{copy, history};
use cantrip_oracle as oracle;

/// Raid: "If you attacked this turn, you may have this creature enter as a copy of any creature on the battlefield" (CR 614.1c, 707.2):
/// you did if any creature of yours was declared as an attacker this turn, wherever it is now (the rulings). "You" is the player it
/// enters under. A choice, not a target (CR 608.2d).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    if history::creatures_attacked_with(g, entry.controller) == 0 {
        return Ok(());
    }
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |_, copy| copy)
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::PROTEAN_RAIDER };
