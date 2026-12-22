use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_oracle as oracle;

/// "Scry 3." (CR 701.22a): look at the top three cards of your library, then put any number of them on the bottom and the
/// rest on top in any order.
fn scry_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 3)
}

/// "Buyback {2} (You may pay an additional {2} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], scry_three),
    kicker: kicker(mana("{2}")),
    replacements: &[BUYBACK],
    ..oracle::MYSTIC_SPECULATION
};
