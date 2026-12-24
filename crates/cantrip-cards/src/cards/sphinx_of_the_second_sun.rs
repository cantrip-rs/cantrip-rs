use cantrip_api::*;
use cantrip_mechanics::triggers::EACH_OF_YOUR_POSTCOMBAT_MAIN_PHASES;
use cantrip_oracle as oracle;

/// "At the beginning of each of your postcombat main phases, there is an additional beginning phase after this phase" (CR 500.8, 505.1a):
/// a whole beginning phase (untap, upkeep, and draw steps, CR 501-504) inserted directly after the main phase under way. It is
/// the current turn's, so effects "until your next turn" do not expire at it (the 2020-11-10 ruling).
fn add_a_beginning_phase(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    g.add_phases(PhaseAnchor::Current, &[PhaseSpec::Whole(Phase::Beginning)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EACH_OF_YOUR_POSTCOMBAT_MAIN_PHASES,
            add_a_beginning_phase,
            "At the beginning of each of your postcombat main phases, there is an additional beginning phase after this phase.",
        ),
    ],
    ..oracle::SPHINX_OF_THE_SECOND_SUN
};
