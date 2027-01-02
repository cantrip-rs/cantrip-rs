use cantrip_api::*;
use cantrip_mechanics::effects::may_return_first_target_to_hand;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{statics, targets};
use cantrip_oracle as oracle;

/// "Target card with awaken from your graveyard" (CR 115.1, 702.113a): a card in the asker's own graveyard that has awaken, which is
/// one of its ways of `WayKind::Awaken`.
fn card_with_awaken_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[])
        && matches!(t, Target::Object(id) if q.card(q.chars(id).card).ways.iter().any(|way| way.kind == WayKind::Awaken))
}

const CARD_WITH_AWAKEN_IN_YOUR_GRAVEYARD: TargetSpec = target(card_with_awaken_in_your_graveyard);

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::your_land_creatures, statics::have_flying, "Land creatures you control have flying.")],
    abilities: &[triggered(
        THIS_ENTERS,
        may_return_first_target_to_hand,
        "When this creature enters, you may return target card with awaken from your graveyard to your hand.",
    )
    .targets(&[CARD_WITH_AWAKEN_IN_YOUR_GRAVEYARD])],
    ..oracle::HALIMAR_TIDECALLER
};
