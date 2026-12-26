use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{kicker, prevention, targets};
use cantrip_oracle as oracle;

/// "Buyback—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast this spell. If you do, put
/// this card into your hand as it resolves.)" (CR 702.27a, 118.8): a non-mana buyback cost, paid with the other costs; the
/// card goes to hand only if it was paid, and it is not offered if no land can be sacrificed.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevention::all_combat_damage_listed_first_this_turn),
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    optional_cost: Some(kicker::non_mana(sacrifice(1, targets::filters::land))),
    labels: &["Cast without buyback", "Buyback\u{2014}Sacrifice a land"],
    replacements: &[BUYBACK],
    ..oracle::CONSTANT_MISTS
};
