use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "If you tap a permanent for mana" (CR 614.1a, 106.12b): any permanent, tapped for mana by this permanent's
/// controller. Mana a triggered ability adds is not mana the permanent produces (the ruling).
fn you_tap_a_permanent_for_mana(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ManaProduction(m) if m.player == asker.controller)
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ManaProduction,
        you_tap_a_permanent_for_mana,
        mana::produce_three_times_as_much,
        "If you tap a permanent for mana, it produces three times as much of that mana instead.",
    )],
    ..oracle::NYXBLOOM_ANCIENT
};
