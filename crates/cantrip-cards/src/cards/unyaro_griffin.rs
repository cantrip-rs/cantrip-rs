use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Red instant or sorcery spell" (CR 105.2, 205.2a): an instant or sorcery spell that is red. The colour word is read through the
/// source's own text, so a card that changes the word follows it.
fn red_instant_or_sorcery(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::instant_or_sorcery_spell_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).colors.has(q.words(asker.source).color(Color::Red)))
}

/// "Sacrifice this creature: Counter target red instant or sorcery spell." (CR 701.21a, 701.6a): the sacrifice is the cost; the spell
/// is countered only while it is still a legal target (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::counter_first_target, "Sacrifice this creature: Counter target red instant or sorcery spell.")
        .targets(&[target(red_instant_or_sorcery)])],
    ..oracle::UNYARO_GRIFFIN
};
