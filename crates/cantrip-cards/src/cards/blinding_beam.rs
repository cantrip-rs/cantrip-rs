use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, lasting_rules, targets};
use cantrip_oracle as oracle;

/// Mode two's effect: the rule is read from the target player as the spell resolves, and a target no longer legal does nothing
/// (CR 608.2b).
fn creatures_dont_untap_during_next_untap_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.add_lasting_rule(item, 0, Target::Player(player), Duration::DuringNextUntapStepOf(player));
    Ok(())
}

/// Each mode is chosen on its own (CR 700.2). Entwined, the tap comes first (CR 702.42b). Each mode keeps its own targets
/// (CR 608.2b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::tap_targets, "Tap two target creatures.").targets(&[targets::CREATURE.between(2, 2)]),
    mode(creatures_dont_untap_during_next_untap_step, "Creatures don't untap during target player's next untap step.")
        .targets(&[targets::PLAYER]),
]);

/// "Entwine {1}" (CR 702.42a), on top of {2}{W}.
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{1}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {1} (choose both)"],
    lasting_rules: &[LastingRule {
        text: "Creatures don't untap during target player's next untap step.",
        rule: LastingRuleKind::DoesntUntap,
        applies: lasting_rules::every_creature,
    }],
    ..oracle::BLINDING_BEAM
};
