use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may put target enchantment card from your graveyard on top of your library. If you do, you gain
/// life equal to its mana value." The card is chosen as the trigger goes on the stack (CR 603.3d), and the question is asked as the
/// ability resolves (CR 608.2d): nothing happens when it is declined, or when the card is no longer there (CR 608.2b). The life is
/// the mana value as it last existed in the graveyard, read before the card moves (CR 608.2h).
fn may_put_on_top_then_gain_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&effects::MAY_PUT_TARGET_ON_TOP))? {
        return Ok(());
    }
    let life = g.mana_value(card);
    g.put_into_library(&[card], LibraryPlace::Top);
    g.gain_life(item.controller, life as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, may_put_on_top_then_gain_its_mana_value, "When this creature enters, you may put target enchantment card from your graveyard on top of your library. If you do, you gain life equal to its mana value.")
        .targets(&[targets::ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::LAGONNA_BAND_STORYTELLER
};
