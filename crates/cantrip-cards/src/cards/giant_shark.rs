use cantrip_api::*;
use cantrip_mechanics::{effects, history, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks or becomes blocked by a creature that has been dealt damage this turn" (CR 603.2, 509.3b, 120.2).
fn blocks_or_becomes_blocked_by_damaged_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let other = triggers::other_creature_in_block_with_this(q, asker.source, event)?;
    if history::was_dealt_damage_this_turn(q.history(), other) {
        return Fired::about(Target::Object(other));
    }
    None
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::BLOCKS, blocks_or_becomes_blocked_by_damaged_creature),
            effects::this_gets_and_gains_trample::<2, 0>,
            "Whenever this creature blocks or becomes blocked by a creature that has been dealt damage this turn, this creature gets +2/+0 and gains trample until end of turn.",
        ),
        state_triggered(
            lands::you_control_no_islands,
            effects::sacrifice_self,
            "When you control no Islands, sacrifice this creature.",
        ),
    ],
    attack_rules: &[lands::attack_rule_defender_controls::<{ lands::sub(Subtype::Island) }>],
    ..oracle::GIANT_SHARK
};
