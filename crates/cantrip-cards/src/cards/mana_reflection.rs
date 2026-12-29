use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "If you tap a permanent for mana" (CR 106.12, 106.12b): any permanent, tapped for mana by this enchantment's controller.
fn a_permanent_tapped_for_mana_by_you(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ManaProduction(m) if m.player == asker.controller)
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ManaProduction,
        a_permanent_tapped_for_mana_by_you,
        mana::produce_times_as_much::<2>,
        "If you tap a permanent for mana, it produces twice as much of that mana instead.",
    )],
    ..oracle::MANA_REFLECTION
};
