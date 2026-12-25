use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, effects::may_untap_target, "Whenever this creature deals combat damage to a player, you may untap target creature.")
            .targets(&[targets::CREATURE]),
        // "{W}: This creature gets +0/+1 until end of turn." (CR 613.4c)
        ability(cost("{W}"), effects::pump_self::<0, 1>, "{W}: This creature gets +0/+1 until end of turn."),
    ],
    ..oracle::BEACON_HAWK
};
