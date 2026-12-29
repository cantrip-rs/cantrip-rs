use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each opponent who cast a spell this turn can't attack with creatures." (CR 508.1c, 601.2i): each opponent alone, by the
/// spells they themselves cast this turn, one cast before this entered too (the ruling); a copy was not cast (CR 707.10).
fn opponents_who_cast_cant_attack(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    let player = q.controller(attacker);
    player == asker.controller || q.history().casts_by(player).next().is_none()
}

/// "Each opponent who attacked with a creature this turn can't cast spells." (CR 101.2, 508.1, 601.3): one declared attacker
/// this turn, whether or not it is still there; a creature put onto the battlefield attacking was never declared (CR 508.4).
fn opponents_who_attacked_cant_cast(q: &dyn Query, asker: &Asker, player: PlayerId, _: Zone) -> bool {
    player == asker.controller || q.history().creatures_attacked_with(player) == 0
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[opponents_who_cast_cant_attack],
    cast_rules: &[opponents_who_attacked_cant_cast],
    ..oracle::ANGELIC_ARBITER
};
