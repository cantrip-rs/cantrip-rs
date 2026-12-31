use cantrip_api::*;
use cantrip_mechanics::replacements::opponents_enter_tapped_apply;
use cantrip_oracle as oracle;

/// "Each player can't cast more than one non-Phyrexian spell each turn" (CR 101.2, 601.3): judged on the spell about to be
/// cast, for its caster, and on each earlier spell of this turn as it was cast, this on the battlefield then or not and the
/// spell countered or not (rulings). The creature type is a word of this text (CR 612.2).
fn one_non_phyrexian_spell(q: &dyn Query, asker: &Asker, player: PlayerId, spell: ObjectId) -> bool {
    let phyrexian = q.words(asker.source).subtype(Subtype::Phyrexian);
    q.chars(spell).has_subtype(phyrexian)
        || !q.history().casts_by(player).any(|c| c.spell != spell && !c.chars(q).has_subtype(phyrexian))
}

/// "Non-Phyrexian creatures enter tapped" (CR 614.1d): judged as the creature would exist on the battlefield (CR 614.12).
fn a_non_phyrexian_creature_enters(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::ZoneChange(z) = proposal else { return false };
    let chars = q.chars(z.object);
    z.to.is(ZoneKind::Battlefield)
        && !z.tapped
        && chars.is(CardType::Creature)
        && !chars.has_subtype(q.words(asker.source).subtype(Subtype::Phyrexian))
}

pub static CARD: CardDef = CardDef {
    spell_rules: &[one_non_phyrexian_spell],
    replacements: &[replacement(ReplacementKind::ZoneChange, a_non_phyrexian_creature_enters, opponents_enter_tapped_apply, "non-Phyrexian creatures enter tapped")],
    ..oracle::PHYREXIAN_CENSOR
};
