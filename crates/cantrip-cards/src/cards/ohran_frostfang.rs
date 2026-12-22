use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, cantrip_mechanics::statics::attacking_creatures_you_control, cantrip_mechanics::statics::have_deathtouch, "Attacking creatures you control have deathtouch."),
    ],
    abilities: &[
        triggered(when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player), |g, item| effects::draw(g, item, 1), "Whenever a creature you control deals combat damage to a player, draw a card."),
    ],
    ..oracle::OHRAN_FROSTFANG
};
