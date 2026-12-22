use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::attacks_each_combat_if_able;
use cantrip_mechanics::statics::itself;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able."),
    ],
    abilities: &[
        triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        effects::plus_one_counter_on_this,
        "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
    ),
    ],
    ..oracle::BLOODCRAZED_NEONATE
};
