use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets};
use cantrip_oracle as oracle;

/// "Target nonland permanent or suspended card" (CR 115.1, 702.62b): a permanent on the battlefield that is not a land, or a
/// suspended card whoever owns it.
fn nonland_permanent_or_suspended_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && !q.chars(id).is(CardType::Land)) || suspend::suspended_card(q, asker, t)
}

/// "Return target nonland permanent or suspended card to its owner's hand." (CR 400.3, 702.62b): the owner's hand, whether the
/// target is on the battlefield or suspended in exile, and a spell whose only target has become illegal does nothing (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonland_permanent_or_suspended_card)], effects::return_first_target_to_hand),
    ..oracle::VENSERS_DIFFUSION
};
