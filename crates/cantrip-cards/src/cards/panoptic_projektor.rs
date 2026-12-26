use cantrip_api::*;
use cantrip_mechanics::face_down;
use cantrip_oracle as oracle;

/// "The next face-down creature spell you cast this turn costs {3} less to cast" (CR 611.2c, 601.2f, 118.7a): the effect is made for the
/// player and lasts the turn, or until that spell is cast; a spell cast before it was made doesn't use it up.
fn next_face_down_creature_spell_costs_less(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.spells_cost_this_turn(item, item.controller, 0);
    Ok(())
}

fn three_less(_: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(3)
}

/// "If turning a face-down permanent face up causes a triggered ability of a permanent you control to trigger, that ability triggers an
/// additional time" (CR 603.2d, 708.8): whoever turns whichever permanent up, "when this is turned face up" and "whenever a permanent is
/// turned face up" alike.
fn turning_face_up_triggers_again(_: &dyn Query, asker: &Asker, event: &Event, triggering: &Triggering) -> bool {
    matches!(event, Event::TurnedFaceUp { .. }) && triggering.of_a_permanent_controlled_by(asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        next_face_down_creature_spell_costs_less,
        "{T}: The next face-down creature spell you cast this turn costs {3} less to cast.",
    )],
    lasting_cost_changes: &[LastingCostChange {
        text: "The next face-down creature spell you cast this turn costs {3} less to cast.",
        change: three_less,
        next: Some(face_down::creature),
    }],
    additional_triggers: &[turning_face_up_triggers_again],
    ..oracle::PANOPTIC_PROJEKTOR
};
