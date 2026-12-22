use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{effects, kicker, targets};
use cantrip_oracle as oracle;

/// "Buyback—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast this spell. If you do, put
/// this card into your hand as it resolves.)" (CR 702.27a, 118.8): a non-mana buyback cost, paid with the other costs.
/// "You gain 2 life." (CR 119.3) is the shared effect.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::gain_life_amount::<2>),
    optional_cost: Some(kicker::non_mana(sacrifice(1, targets::filters::land))),
    labels: &["Cast without buyback", "Buyback\u{2014}Sacrifice a land"],
    replacements: &[BUYBACK],
    ..oracle::REAPING_THE_REWARDS
};
