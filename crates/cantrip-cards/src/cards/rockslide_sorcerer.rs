use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant, sorcery, or Wizard spell" (CR 603.2, 601.2i): one cast is one trigger, however many of the
/// three the spell is (CR 603.2c). Wizard is a word of this ability's text (CR 612.2), judged on the spell as it is on the
/// stack, so a kindred Wizard card that is no creature counts.
fn you_cast_an_instant_sorcery_or_wizard_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller => {
            let chars = q.chars(*spell);
            let wizard = q.words(me.source).subtype(Subtype::Wizard);
            (chars.is(CardType::Instant) || chars.is(CardType::Sorcery) || chars.has_subtype(wizard)).then_some(Fired { subject: Target::None, data: [0, 0] })
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_an_instant_sorcery_or_wizard_spell),
        effects::damage_first_target::<1>,
        "Whenever you cast an instant, sorcery, or Wizard spell, this creature deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::ROCKSLIDE_SORCERER
};
