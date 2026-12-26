use cantrip_api::*;
use cantrip_mechanics::{affinity, delayed, effects, tokens};
use cantrip_oracle as oracle;

/// "The next spell you cast this turn": whichever spell that is.
fn any_spell(_: &dyn Query, _: ObjectId) -> bool {
    true
}

/// "The next spell you cast this turn has affinity for artifacts." (CR 702.41a, 611.2c, 601.2f): made for the player, whether or not
/// Saheeli stays on the battlefield; the artifacts are counted as that spell is cast.
fn next_spell_has_affinity(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.spells_cost_this_turn(item, item.controller, 0);
    Ok(())
}

/// "For each artifact you control, create a token that's a copy of it. Those tokens gain haste. Exile those tokens at the beginning of
/// the next end step." (CR 707.2, 611.2a, 603.7c): the artifacts controlled as it resolves, copied together.
fn copy_each_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let copies: Vec<_> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Artifact))
        .map(|id| (g.copiable_values(id), item.controller))
        .collect();
    let made = g.create_token_copies_together(&copies)?;
    instruction(g, |g| {
        for &token in &made {
            effects::gain_haste(g, item.object, token);
        }
    });
    delayed::at_next_end_step_about(g, item, 0, &made);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), tokens::create_a_servo, "+1: Create a 1/1 colorless Servo artifact creature token."),
        ability(
            loyalty(1),
            next_spell_has_affinity,
            "+1: The next spell you cast this turn has affinity for artifacts. (It costs {1} less to cast for each artifact you control as you cast it.)",
        ),
        ability(
            loyalty(-7),
            copy_each_artifact,
            "\u{2212}7: For each artifact you control, create a token that's a copy of it. Those tokens gain haste. Exile those tokens at the beginning of the next end step.",
        ),
    ],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile those tokens at the beginning of the next end step.")],
    lasting_cost_changes: &[LastingCostChange {
        text: "The next spell you cast this turn has affinity for artifacts.",
        change: affinity::for_artifacts,
        next: Some(any_spell),
    }],
    ..oracle::SAHEELI_THE_GIFTED
};

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];
