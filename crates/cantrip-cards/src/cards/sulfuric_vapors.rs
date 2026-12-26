use cantrip_api::*;
use cantrip_mechanics::{replacements::plus, targets};
use cantrip_oracle as oracle;

/// "If a red spell would deal damage to a permanent or player" (CR 614.1a): the source is a spell (on the stack, or as it last was
/// there, CR 608.2h), red as an object. Ghostly Flame's rulings (2004-10-04): "It does not change the color of the source"; a red spell
/// it makes a colorless source of damage is still a red spell.
fn red_spell_would_deal_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if targets::spell_or_last_known(q, d.source).is_some()
        && q.chars(d.source).colors.has(q.words(asker.source).color(Color::Red)))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        red_spell_would_deal_damage,
        plus::<1>,
        "If a red spell would deal damage to a permanent or player, it deals that much damage plus 1 to that permanent or player instead.",
    )],
    ..oracle::SULFURIC_VAPORS
};
