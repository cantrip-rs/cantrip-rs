use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

/// "Medomai can't attack during extra turns" (CR 508.1c, 500.7): any player's extra turn, whatever made it, asked as attackers are
/// declared.
fn cant_attack_during_extra_turns(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    attacker != asker.source || q.state().turn.extra == 0
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[cant_attack_during_extra_turns],
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::take_an_extra_turn,
        "Whenever Medomai deals combat damage to a player, take an extra turn after this one.",
    )],
    ..oracle::MEDOMAI_THE_AGELESS
};
