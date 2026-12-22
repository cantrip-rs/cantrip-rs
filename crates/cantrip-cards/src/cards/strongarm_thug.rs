use cantrip_api::*;
use cantrip_mechanics::effects::may_return_first_target_to_hand;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Target Mercenary card in your graveyard" (CR 115.1): a card you own in your graveyard with the Mercenary subtype, of any card type.
fn mercenary_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Mercenary])
}

const MERCENARY_CARD_IN_YOUR_GRAVEYARD: TargetSpec = target(mercenary_card_in_your_graveyard);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, may_return_first_target_to_hand, "When this creature enters, you may return target Mercenary card from your graveyard to your hand.")
        .targets(&[MERCENARY_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::STRONGARM_THUG
};
