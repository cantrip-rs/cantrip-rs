use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{targets, text_change};
use cantrip_oracle as oracle;

/// "Change the text of target permanent by replacing all instances of one color word with another or one basic land type
/// with another until end of turn" (CR 612), the words chosen as it resolves (CR 608.2d). A target gone illegal leaves the
/// spell with no target: it does nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let words = text_change::color_word_or_basic_land_type(g, item.controller, item.object)?;
    text_change::change(g, item.object, permanent, words, Duration::EndOfTurn);
    Ok(())
}

/// "Buyback {2} (You may pay an additional {2} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], effect),
    labels: text_change::LABELS,
    kicker: kicker(mana("{2}")),
    replacements: &[BUYBACK],
    ..oracle::WHIM_OF_VOLRATH
};
