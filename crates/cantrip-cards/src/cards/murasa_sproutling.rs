use cantrip_api::*;
use cantrip_mechanics::kicker::{prints_a_kicker, was_kicked};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target card with a kicker ability from your graveyard": judged by what the card prints (CR 702.33a), whether or not it was ever
/// kicked, and none while an effect has it lose its abilities there (Yixlid Jailer, CR 613.1f).
fn kicker_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    match t {
        Target::Object(id) => targets::any_card_in_your_graveyard(q, asker, t) && prints_a_kicker(q, id) && !q.lost_all_abilities(id),
        _ => false,
    }
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}{G}")),
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this creature enters, if it was kicked, return target card with a kicker ability from your graveyard to your hand.",
    )
    .targets(&[target(kicker_card_in_your_graveyard)])
    .condition(was_kicked)],
    ..oracle::MURASA_SPROUTLING
};
