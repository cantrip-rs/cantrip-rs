use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Ukkima, Stalking Shadow", "Partner with Ukkima, Stalking Shadow (When this creature enters, target player may put Ukkima into their hand from their library, then shuffle.)"),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player_about_it),
            effects::plus_one_counter_on_that_permanent,
            "Whenever a creature you control deals combat damage to a player, put a +1/+1 counter on that creature.",
        ),
    ],
    ..oracle::CAZUR_RUTHLESS_STALKER
};
