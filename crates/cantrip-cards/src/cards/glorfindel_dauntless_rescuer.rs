use cantrip_api::*;
use cantrip_mechanics::{combat, effects, lasting_rules, triggers};
use cantrip_oracle as oracle;

/// "Glorfindel gets +1/+1 until end of turn", which it does whichever mode is chosen, and "Glorfindel must be blocked this turn if
/// able." (CR 509.1c): the card's first lasting rule.
fn grow_and_must_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets::<1, 1>(g, item)?;
    g.end_sentence();
    combat::this_must_be_blocked_this_turn(g, item)
}

/// "Glorfindel gets +1/+1 until end of turn", and "Glorfindel can't be blocked by more than one creature each combat this turn." (CR
/// 509.1b): the card's second lasting rule. It is no ability of Glorfindel's, so losing its abilities does not end it (CR 611.2a).
fn grow_and_one_blocker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets::<1, 1>(g, item)?;
    g.end_sentence();
    g.add_lasting_rule(item, 1, Target::Object(item.object), Duration::EndOfTurn);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(grow_and_must_be_blocked, "Glorfindel must be blocked this turn if able."),
    mode(grow_and_one_blocker, "Glorfindel can't be blocked by more than one creature each combat this turn."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::YOU_SCRY,
        &MODAL,
        "Whenever you scry, choose one and Glorfindel gets +1/+1 until end of turn. \u{2022} Glorfindel must be blocked this turn if able. \u{2022} Glorfindel can't be blocked by more than one creature each combat this turn.",
    )],
    lasting_rules: &[
        LastingRule { text: "Glorfindel must be blocked this turn if able.", ..combat::MUST_BE_BLOCKED_THIS_TURN },
        LastingRule {
            text: "Glorfindel can't be blocked by more than one creature each combat this turn.",
            rule: LastingRuleKind::CantBeBlockedByMoreThanOne,
            applies: lasting_rules::the_object_named,
        },
    ],
    ..oracle::GLORFINDEL_DAUNTLESS_RESCUER
};
