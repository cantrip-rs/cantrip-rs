use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_oracle as oracle;

/// "Draw a card." (CR 121.1): the spell's controller draws one card.
fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

/// "Buyback {5} (You may pay an additional {5} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_a_card),
    kicker: kicker(mana("{5}")),
    replacements: &[BUYBACK],
    ..oracle::WHISPERS_OF_THE_MUSE
};
