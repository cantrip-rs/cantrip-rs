use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

/// "Sliver creatures you control have "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it."" (CR
/// 613.1f, 510.2, 603.2). Supplementation Node grants the same trigger to artifact creatures.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::plus_one_counter_on_this,
        "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "Sliver creatures you control have \"Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.\"",
    )],
    ..oracle::TEMPERED_SLIVER
};
