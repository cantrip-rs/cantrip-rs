use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a Faerie or Wizard permanent spell" (CR 603.2, 110.4a), about the spell: an instant or sorcery is no
/// permanent spell, whatever creature types it has. Both types are words of this card's text (CR 612.2).
fn faerie_or_wizard_permanent_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller => {
            let chars = q.chars(*spell);
            let words = q.words(me.source);
            (targets::is_permanent_card(&chars)
                && (chars.has_subtype(words.subtype(Subtype::Faerie)) || chars.has_subtype(words.subtype(Subtype::Wizard))))
            .then(|| Fired::about(Target::Object(*spell)))
            .flatten()
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2}"),
        // "Copy it. (The copy becomes a token.)" (CR 707.10, 608.3f)
        triggered(
            when_asked(EventMask::SPELL_CAST, faerie_or_wizard_permanent_spell_you_cast),
            copy::copy_that_spell,
            "Whenever you cast a Faerie or Wizard permanent spell, copy it. (The copy becomes a token.)",
        ),
    ],
    ..oracle::ARCHMAGE_OF_ECHOES
};
