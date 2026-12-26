use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "As long as there are four or more quest counters on this enchantment, untap all creatures you control during each
/// other player's untap step" (CR 502.3, 611.3a): asked as each such untap step untaps, of the counters the enchantment has then.
fn creatures_you_control_while_four_quest_counters(q: &dyn Query, asker: &Asker, object: ObjectId) -> bool {
    q.obj(asker.source).counters(CounterKind::Quest) >= 4 && statics::creature_you_control(q, asker, object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TAPPED, triggers::creature_you_control_becomes_tapped),
        effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
        "Whenever a creature you control becomes tapped, you may put a quest counter on this enchantment.",
    )],
    untap_in_others_untap_steps: &[creatures_you_control_while_four_quest_counters],
    ..oracle::QUEST_FOR_RENEWAL
};
