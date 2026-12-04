use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Enchanted player can't gain life" (CR 119.7, 303.4): the player this Aura is attached to.
fn enchanted_player_cant_gain_life(q: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    q.obj(asker.source).attached_player == Some(player)
}

/// "Whenever enchanted player is dealt damage" (CR 120.2, 603.2c): damage to the player this Aura is attached to, who is the
/// trigger's subject ("they"); damage dealt all at once triggers it once (`when_dealt_damage`).
fn to_the_enchanted_player(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    matches!(dealt.target, Target::Player(p) if q.obj(me.source).attached_player == Some(p))
}

pub static CARD: CardDef = CardDef {
    cant_gain_life: &[enchanted_player_cant_gain_life],
    abilities: &[triggered(
        when_dealt_damage(to_the_enchanted_player),
        effects::subject_player_loses_half_their_life,
        "Whenever enchanted player is dealt damage, they lose half their life, rounded up.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::GRIEVOUS_WOUND
};
