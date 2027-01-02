use cantrip_api::*;
use cantrip_mechanics::effects::may_return_first_target_to_hand;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

/// "Target Arcane card from your graveyard" (CR 115.1): a card you own in your graveyard with the Arcane subtype, of any card type.
fn arcane_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Arcane])
}

const ARCANE_CARD_IN_YOUR_GRAVEYARD: TargetSpec = target(arcane_card_in_your_graveyard);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        may_return_first_target_to_hand,
        "Whenever The Unspeakable deals combat damage to a player, you may return target Arcane card from your graveyard to your hand.",
    )
    .targets(&[ARCANE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::THE_UNSPEAKABLE
};
