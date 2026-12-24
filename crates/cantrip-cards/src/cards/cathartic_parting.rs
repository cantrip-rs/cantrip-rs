use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// The owner of the target permanent shuffles it into their library, then you may shuffle up to four target cards
/// from your graveyard into your library. A permanent that is no longer a legal target does nothing and has no owner
/// to shuffle (CR 608.2b); the second sentence is a "you may" asked as it resolves, and a yes shuffles the caster's
/// library even when no card of it remains a legal target (CR 701.24c-d).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(permanent) = targets::object(g, item, 0) {
        g.put_into_library(&[permanent], LibraryPlace::ShuffledIn);
    }

    library::may_shuffle_targets_into_your_library(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[ targets::ARTIFACT_OR_ENCHANTMENT_AN_OPPONENT_CONTROLS, up_to(4, targets::any_card_in_your_graveyard), ], effect),
    ..oracle::CATHARTIC_PARTING
};
