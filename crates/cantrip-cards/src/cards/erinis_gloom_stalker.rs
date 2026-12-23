use cantrip_api::*;
use cantrip_mechanics::{lands, targets, triggers};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Return target land card from your graveyard to the battlefield", if it is still a legal target.
fn return_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::return_target_land_card_from_graveyard(g, item, 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        return_land,
        "Whenever Erinis attacks, return target land card from your graveyard to the battlefield.",
    )
    .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::ERINIS_GLOOM_STALKER
};
