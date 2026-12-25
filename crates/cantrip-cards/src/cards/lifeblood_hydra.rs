use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::power_or_last_known;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "When this creature dies, you gain life and draw cards equal to its power" (CR 700.4, 119.3, 121.1): the power is the last
/// known one (CR 113.7a, 608.2h), so the life gained and the cards drawn are the same number; none for a power of 0 or less
/// (CR 107.1b).
fn gain_life_and_draw_cards_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = power_or_last_known(g, item.object);
    effects::gain_life(g, item, power)?;
    effects::draw_cards_equal_to_this_power(g, item)
}

pub static CARD: CardDef = CardDef {
    // "This creature enters with X +1/+1 counters on it" (CR 614.1c, 122.1)
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[triggered(
        THIS_DIES,
        gain_life_and_draw_cards_equal_to_its_power,
        "When this creature dies, you gain life and draw cards equal to its power.",
    )],
    ..oracle::LIFEBLOOD_HYDRA
};
