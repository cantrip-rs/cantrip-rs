use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "If you cast it from your hand and there are five or more other creatures on the battlefield" (CR 603.4): an intervening "if",
/// asked as the ability triggers and again as it resolves; anyone's creatures count, the Regent never.
fn cast_from_hand_with_five_other_creatures(q: &dyn Query, asker: &Asker) -> bool {
    history::if_you_cast_it_from_your_hand(q, asker)
        && q.state().battlefield().iter().filter(|&&id| id != asker.source && q.chars(id).is(CardType::Creature)).count() >= 5
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::destroy_all_other_creatures,
        "When this creature enters, if you cast it from your hand and there are five or more other creatures on the battlefield, destroy all other creatures.",
    )
    .condition(cast_from_hand_with_five_other_creatures)],
    ..oracle::DEATHBRINGER_REGENT
};
