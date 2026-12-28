use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deals_combat_damage_to_player_about_it::<{ lands::sub(Subtype::Vampire) }>),
        effects::plus_one_counter_on_that_permanent,
        "Whenever a Vampire you control deals combat damage to a player, put a +1/+1 counter on it.",
    )],
    ..oracle::RAKISH_HEIR
};
