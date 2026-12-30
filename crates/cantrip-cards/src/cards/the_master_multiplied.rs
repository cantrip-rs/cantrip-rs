use cantrip_api::*;
use cantrip_mechanics::{myriad, targets};
use cantrip_oracle as oracle;

fn creature_token_you_control(q: &dyn Query, me: &Asker, id: ObjectId) -> bool {
    targets::token_you_control(q, me, id) && q.chars(id).is(CardType::Creature)
}

/// "Triggered abilities you control can't cause you to ..." (CR 101.2): the ability and the token both belong to this permanent's controller.
fn your_own_triggers_leave_your_creature_tokens(q: &dyn Query, me: &Asker, player: PlayerId, id: ObjectId) -> bool {
    player == me.controller && creature_token_you_control(q, me, id)
}

pub static CARD: CardDef = CardDef {
    abilities: &[myriad::TRIGGER],
    legend_rule_exempt: &[creature_token_you_control],
    triggered_cause_bans: &[your_own_triggers_leave_your_creature_tokens],
    delayed: &[myriad::EXILE],
    ..oracle::THE_MASTER_MULTIPLIED
};
