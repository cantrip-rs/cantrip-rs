use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "If you would copy a spell one or more times" (CR 614.1a, 707.10): a spell, not an ability; an instruction that
/// makes no copy is not asked about.
fn you_would_copy_a_spell(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::SpellCopies(c) if c.copier == asker.controller)
}

/// "... instead copy it that many times plus an additional time." Each Staff applies once (CR 614.5), so two add two. The core lets
/// the copier choose new targets for the additional copy whatever the first effect said (`Game::copy_spell_times`).
fn an_additional_time(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::SpellCopies(c) = proposal {
        c.count += 1;
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(ReplacementKind::SpellCopies, you_would_copy_a_spell, an_additional_time, "copies it an additional time")],
    abilities: &[ability(
        cost("{7}, {T}"),
        copy::copy_target_spell,
        "{7}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_SPELL_YOU_CONTROL])],
    ..oracle::TWINNING_STAFF
};
