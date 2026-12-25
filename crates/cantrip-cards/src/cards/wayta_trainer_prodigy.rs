use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "This ability costs {2} less to activate if it targets two creatures you control" (CR 601.2f, 602.2b): the two targets as the
/// total cost is determined, once they are announced (CR 601.2c); generic mana only (CR 118.7a).
fn less_for_two_creatures_you_control(q: &dyn Query, asker: &Asker, _: Costed, targets: &[Target]) -> CostDelta {
    match targets {
        [first, second, ..] if (targets::CREATURE_YOU_CONTROL.filter)(q, asker, *first) && (targets::CREATURE_YOU_CONTROL.filter)(q, asker, *second) => {
            CostDelta::less(2)
        }
        _ => CostDelta::NONE,
    }
}

/// "If a creature you control being dealt damage causes a triggered ability of a permanent you control to trigger, that ability
/// triggers an additional time" (CR 603.2d): the damage is dealt to a creature you control, and the ability is one of a permanent
/// you control. Each extra triggering is put on the stack with its own modes and targets (the rulings).
fn creature_you_control_dealt_damage_triggers_again(q: &dyn Query, asker: &Asker, event: &Event, triggering: &Triggering) -> bool {
    triggering.of_a_permanent_controlled_by(asker.controller)
        && DamageDealt::of(event).is_some_and(|dealt| match dealt.target {
            Target::Object(creature) => q.controller(creature) == asker.controller && q.chars(creature).is(CardType::Creature),
            _ => false,
        })
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{G}, {T}"), fight::first_target_fights_second, "{2}{G}, {T}: Target creature you control fights another target creature. This ability costs {2} less to activate if it targets two creatures you control.")
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN])
        .cost_change(less_for_two_creatures_you_control)],
    additional_triggers: &[creature_you_control_dealt_damage_triggers_again],
    ..oracle::WAYTA_TRAINER_PRODIGY
};
