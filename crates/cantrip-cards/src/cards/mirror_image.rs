use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of a creature you control" (CR 614.1c, 707.2): a choice, not a target (CR 608.2d), of the
/// player it enters under (CR 614.12). With no creature of theirs nothing is asked.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy_of_creature_you_control(g, entry, |_, copy| copy)
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::MIRROR_IMAGE };
