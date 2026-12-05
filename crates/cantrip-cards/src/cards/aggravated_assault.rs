use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Untap all creatures you control" (CR 701.26b): every creature the ability's controller controls as it resolves, untapped
/// together by one instruction, and no other permanent. "After this main phase, there is an additional combat phase followed by an
/// additional main phase" (CR 500.8, 505.1a): both are inserted directly after the main phase under way, in the order
/// printed; a later activation in the same main phase puts its pair before the earlier one's. "Activate only as a sorcery"
/// (CR 602.5d, 307.1) means the ability is activated, and so resolves, only in a main phase of its controller's turn.
fn untap_and_add_phases(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_all_creatures_you_control(g, item)?;
    g.end_sentence();
    g.add_phases(PhaseAnchor::Current, &[PhaseSpec::Whole(Phase::Combat), PhaseSpec::Whole(Phase::Main)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{R}{R}"),
        untap_and_add_phases,
        "{3}{R}{R}: Untap all creatures you control. After this main phase, there is an additional combat phase followed by an additional main phase. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::AGGRAVATED_ASSAULT
};
