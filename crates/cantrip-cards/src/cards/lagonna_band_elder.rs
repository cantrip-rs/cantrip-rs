use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, you_control_an_enchantment};
use cantrip_oracle as oracle;

/// "When this creature enters, if you control an enchantment, you gain 3 life." (CR 603.4, 119.3): the intervening "if" asks whether the
/// controller controls an enchantment as the ability would trigger and again as it resolves (`you_control_an_enchantment`). Enchantments
/// the opponents control do not count.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_life_amount::<3>,
        "When this creature enters, if you control an enchantment, you gain 3 life.",
    )
    .condition(|q, asker| you_control_an_enchantment(q, asker.controller))],
    ..oracle::LAGONNA_BAND_ELDER
};
