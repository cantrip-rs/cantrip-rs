use cantrip_api::*;
use cantrip_mechanics::{combat, effects, entwine};
use cantrip_oracle as oracle;

/// "Cast this spell only during combat on your turn." (CR 601.3): any step of the combat phase (CR 506.1) of the caster's turn.
fn during_combat_on_your_turn(q: &dyn Query, asker: &Asker) -> bool {
    combat::during_combat(q) && q.state().turn.active == asker.controller
}

/// "Untap all creatures you control. After this phase, there is an additional combat phase" (CR 701.26b, 500.8): the untap is
/// [`effects::untap_all_creatures_you_control`]; the added combat phase follows this one directly, with no main phase between.
fn untap_all_creatures_and_add_a_combat_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_all_creatures_you_control(g, item)?;
    g.end_sentence();
    g.add_combat_phase();
    Ok(())
}

/// Each mode is chosen on its own (CR 700.2); neither has a target. Entwined, the double strike comes first (CR 702.42b).
static MODAL: ModalDef = entwine::modal(&[
    mode(
        effects::creatures_you_control_get_and_gain::<0, 0, { Keywords::of(&[Keyword::DoubleStrike]).0 }>,
        "Creatures you control gain double strike until end of turn.",
    ),
    mode(
        untap_all_creatures_and_add_a_combat_phase,
        "Untap all creatures you control. After this phase, there is an additional combat phase.",
    ),
]);

/// "Entwine {1}{R}" (CR 702.42a), on top of {3}{R}{R}. "Cast this spell only during combat on your turn" (CR 601.3).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{1}{R}"))),
    cast_only_if: Some(during_combat_on_your_turn),
    labels: &["Cast without entwine (choose one)", "Entwine {1}{R} (choose both)"],
    ..oracle::SAVAGE_BEATING
};
