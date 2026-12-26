use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of any Ally creature on the battlefield" (CR 614.1c, 707.2): a choice, not a target (CR
/// 608.2d). With no Ally creature nothing is asked.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let ally = g.words(entry.object).subtype(Subtype::Ally);
    let candidates = copy::others_on_the_battlefield(g, entry, |c| c.is(CardType::Creature) && c.has_subtype(ally));
    copy::enter_as_copy_of_one_of(g, entry, &candidates, |_, copy| copy, &copy::COPY_AS_ENTERS)
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::JWARI_SHAPESHIFTER };
