use cantrip_api::*;
use cantrip_mechanics::spent;
use cantrip_oracle as oracle;

/// Converge (CR 207.2c): "This creature enters with a +1/+1 counter on it for each color of mana spent to cast it" (CR 614.1c, 122.6).
/// Colorless mana is not a color (CR 105.1), and a copy was not cast, so it has none spent (CR 707.10).
pub static CARD: CardDef = CardDef {
    enters: Some(spent::enters_with_a_plus_one_counter_for_each_color_spent),
    ..oracle::WOODLAND_WANDERER
};
