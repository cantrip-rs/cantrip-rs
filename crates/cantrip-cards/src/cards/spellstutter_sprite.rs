use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

/// "Target spell with mana value X or less, where X is the number of Faeries you control." (CR 115.1, 608.2b): asked as the target is
/// chosen and again as the ability resolves (the ruling), so X is what you control each time, the Sprite counted while it is a
/// Faerie on the battlefield under your control. Faerie is a word of the text (CR 612.2).
fn spell_with_mana_value_at_most_your_faeries(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let faerie = q.words(asker.source).subtype(Subtype::Faerie);
    let most = permanents_with_subtype_you_control(q, asker.controller, faerie);
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.mana_value(id) as usize <= most)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::counter_first_target,
        "When this creature enters, counter target spell with mana value X or less, where X is the number of Faeries you control.",
    )
    .targets(&[target(spell_with_mana_value_at_most_your_faeries)])],
    ..oracle::SPELLSTUTTER_SPRITE
};
