use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::tokens::{self, RAT};
use cantrip_oracle as oracle;

/// "Create a 1/1 black Rat creature token." (CR 111.1, 701.7): one token under the spell's controller.
fn create_a_rat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &RAT, 1)?;
    Ok(())
}

/// "Buyback {4} (You may pay an additional {4} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_a_rat),
    kicker: kicker(mana("{4}")),
    replacements: &[BUYBACK],
    ..oracle::LAB_RATS
};

pub static EXTRA: &[&CardDef] = &[&RAT];
