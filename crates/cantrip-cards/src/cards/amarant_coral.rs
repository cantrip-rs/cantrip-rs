use cantrip_api::*;
use cantrip_mechanics::{effects, statics::{attacks_each_combat_if_able, itself}, triggers};
use cantrip_oracle as oracle;

/// "Amarant Coral attacks each combat if able" (CR 508.1d): a requirement the static gives the Coral itself.
/// "No Mercy": the amount of combat damage dealt to the opponent hit is dealt to each other opponent (CR 120.3, 608.2h).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "Amarant Coral attacks each combat if able.")],
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::deals_combat_damage_to_an_opponent),
        effects::this_deals_that_much_damage_to_each_other_opponent,
        "No Mercy — Whenever Amarant Coral deals combat damage to an opponent, it deals that much damage to each other opponent.",
    )
    .damage_amount()],
    ..oracle::AMARANT_CORAL
};
