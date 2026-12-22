//! Soulshift (CR 702.46a): "Soulshift N" means "When this permanent is put into a graveyard from the battlefield, you may return
//! target Spirit card with mana value N or less from your graveyard to your hand." Each instance triggers separately
//! (CR 702.46b), so two abilities can choose two cards, or the same one.
//!
//! A card with soulshift lists `trigger::<N>("Soulshift N")` among its `abilities`, once for each instance it prints
//! (Forked-Branch Garami prints two), or in its `delayed` to grant it (`statics::grant_delayed_ability`). For a number that is
//! counted ("soulshift X, where X is ...") it lists `counted`, whose trigger condition counts it.
//!
//! The target is chosen as the ability goes on the stack, when the permanent is in the graveyard too: a Spirit whose own mana
//! value is N or less can return itself. It is a card, never a token (CR 108.2b). Whether to return it is asked as the ability
//! resolves. "Spirit" is a word of the keyword's definition and not of the card's text (CR 702.46a, 207.2a), so an effect that
//! changes the text of the permanent (CR 612.2) leaves it.

use crate::{effects, targets, triggers};
use cantrip_api::*;

/// "Target Spirit card with mana value `most` or less from your graveyard" (CR 115.1, 202.3, 205.3m): any card with the
/// subtype, not only a creature card.
fn spirit_card_with_mana_value_at_most(q: &dyn Query, asker: &Asker, t: Target, most: u32) -> bool {
    targets::card_in_your_graveyard_with_mana_value_at_most(q, asker, t, &[], most)
        && matches!(t, Target::Object(id) if q.chars(id).has_subtype(Subtype::Spirit))
}

fn spirit_card<const N: u32>(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    spirit_card_with_mana_value_at_most(q, asker, t, N)
}

/// The N is what the event of `counted` carries (`Query::event_data`): the same as the target is chosen and as it is judged
/// again (CR 608.2b).
fn spirit_card_counted(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    spirit_card_with_mana_value_at_most(q, asker, t, q.event_data()[0])
}

/// "Soulshift N" (CR 702.46a); `text` is the ability as the card prints it.
pub const fn trigger<const N: u32>(text: &'static str) -> AbilityDef {
    triggered(triggers::THIS_DIES, effects::may_return_first_target_to_hand, text).targets(&const { [target(spirit_card::<N>)] })
}

/// "Soulshift X, where X is ..." (CR 702.46a, 107.3i): `dies` is the card's trigger condition, `triggers::this_dies` with X as
/// the first number of its `Fired::data`. It is counted as the permanent dies, so what left together with it can be counted
/// as it last was (CR 603.10a).
pub const fn counted(dies: Trigger, text: &'static str) -> AbilityDef {
    triggered(dies, effects::may_return_first_target_to_hand, text).targets(&const { [target(spirit_card_counted)] })
}
