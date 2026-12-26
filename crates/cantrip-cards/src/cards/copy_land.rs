use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "You may have this enchantment enter as a copy of any land on the battlefield, except it's an enchantment in addition to its other
/// types" (CR 614.1c, 707.2, 707.9b): a choice, not a target (CR 608.2d). It is still a spell cast, not a land played. A later copy of it is
/// an enchantment too.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Land), |_, copy| copy.with_type(CardType::Enchantment))
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::COPY_LAND };
