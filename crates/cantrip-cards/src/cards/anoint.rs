use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next 3 damage that would be dealt to target creature this turn." (CR 615.7): a prevention shield on
/// the one creature the spell targeted, for this turn.
fn prevent_next_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 3);
    Ok(())
}

/// "Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], prevent_next_three),
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 3 damage that would be dealt to target creature this turn.")],
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::ANOINT
};
