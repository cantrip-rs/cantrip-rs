use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of any creature on the battlefield" (CR 614.1c, 707.2): a choice, not a target (CR 608.2d).
/// Declined, or with no creature to copy, it enters as itself, a 0/0.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |_, copy| copy)
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::STUNT_DOUBLE };
