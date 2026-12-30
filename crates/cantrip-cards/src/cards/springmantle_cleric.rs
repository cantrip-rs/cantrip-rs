use cantrip_api::*;
use cantrip_mechanics::spent;
use cantrip_oracle as oracle;

/// "This creature enters with a +1/+1 counter on it for each color of mana spent to cast it." (CR 614.1c, 106.1b): colorless is
/// no color, and no mana was spent on a copy of the spell, which was not cast (CR 707.10).
pub static CARD: CardDef = CardDef {
    enters: Some(spent::enters_with_a_plus_one_counter_for_each_color_spent),
    ..oracle::SPRINGMANTLE_CLERIC
};
