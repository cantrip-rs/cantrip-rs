use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "You may have this enchantment enter as a copy of any artifact or enchantment on the battlefield" (CR 614.1c, 707.2): a choice, not a
/// target (CR 608.2d). Declined, or with nothing to copy, it enters as itself, an enchantment with no abilities.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Artifact) || c.is(CardType::Enchantment), |_, copy| copy)
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::MIRRORMADE };
