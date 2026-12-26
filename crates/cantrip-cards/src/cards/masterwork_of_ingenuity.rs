use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "You may have this Equipment enter as a copy of any Equipment on the battlefield" (CR 614.1c, 707.2): a choice, not a target (CR
/// 608.2d). It enters unattached, whatever the Equipment it copies is attached to (the ruling).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let equipment = g.words(entry.object).subtype(Subtype::Equipment);
    let candidates = copy::others_on_the_battlefield(g, entry, |c| c.has_subtype(equipment));
    copy::enter_as_copy_of_one_of(g, entry, &candidates, |_, copy| copy, &copy::COPY_AS_ENTERS)
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::MASTERWORK_OF_INGENUITY };
