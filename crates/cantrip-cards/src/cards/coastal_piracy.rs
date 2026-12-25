use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control deals combat damage to an opponent" (CR 510.2, 603.2): the player damaged must be an opponent of
/// the controller, so damage your own creature deals you (redirected to you, say) doesn't count.
fn creature_you_control_deals_combat_damage_to_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_deals_combat_damage_to_one_of_your_opponents(q, me, event)
        .filter(|fired| fired.subject.object().is_some_and(|creature| q.controller(creature) == me.controller))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage_to_opponent),
        effects::may_draw_a_card,
        "Whenever a creature you control deals combat damage to an opponent, you may draw a card.",
    )],
    ..oracle::COASTAL_PIRACY
};
