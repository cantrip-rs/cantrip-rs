use cantrip_api::*;
use cantrip_mechanics::{combat, goad, triggers};
use cantrip_oracle as oracle;

/// "Your opponents can't cast spells during combat" (CR 101.2, 506.1): in any step of a combat phase, whoever's turn it is.
fn opponents_cant_cast_during_combat(q: &dyn Query, asker: &Asker, caster: PlayerId, _from: Zone) -> bool {
    !(combat::during_combat(q) && caster != asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
        goad::goad_each_creature_that_player_controls,
        "Whenever a creature you control deals combat damage to a player, goad each creature that player controls. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)",
    )],
    cast_rules: &[opponents_cant_cast_during_combat],
    ..oracle::MARISI_BREAKER_OF_THE_COIL
};
