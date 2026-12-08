use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "Creatures can't attack a player unless that player cast a spell or put a nontoken permanent onto the battlefield during their last turn." (CR 508.1c).
/// Their last turn is the last they took (`history::last_turn_of`): a turn they skipped is not it (CR 614.10).
fn creatures_cant_attack_player_unless_rule(
    q: &dyn Query,
    _: &Asker,
    _: ObjectId,
    defender: Target,
) -> bool {
    let Target::Player(player) = defender else { return true };
    history::last_turn_of(q, player).iter().any(|r| match r.event {
        Event::SpellCast { player: caster, .. } => caster == player,
        Event::ZoneChange { new, to, put_by: Some(putter), .. } =>
            putter == player && to.is(ZoneKind::Battlefield) && !q.state().obj(new).token,
        _ => false,
    })
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[creatures_cant_attack_player_unless_rule],
    ..oracle::ARBORIA
};
