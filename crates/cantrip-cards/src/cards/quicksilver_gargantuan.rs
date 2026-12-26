use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of any creature on the battlefield, except it's 7/7" (CR 614.1c, 707.2, 707.9b): a choice, not a
/// target (CR 608.2d). The copied creature's own power and toughness, an ability that defines them included, are not copied (CR 707.9d).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |_, copy| copy.sized(7, 7))
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::QUICKSILVER_GARGANTUAN };
