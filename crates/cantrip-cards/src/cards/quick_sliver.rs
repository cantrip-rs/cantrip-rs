use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Any player may cast Sliver spells as though they had flash." (CR 702.8, 601.3b): a flash rule that names no caster, so
/// a Sliver spell of every player's has flash for every player. The Sliver is the one with the rule, read through its text.
fn sliver_spells_have_flash(q: &dyn Query, asker: &Asker, spell: ObjectId, _caster: PlayerId) -> bool {
    q.chars(spell).has_subtype(q.words(asker.source).subtype(Subtype::Sliver))
}

pub static CARD: CardDef = CardDef {
    flash_rules: &[sliver_spells_have_flash],
    ..oracle::QUICK_SLIVER
};
