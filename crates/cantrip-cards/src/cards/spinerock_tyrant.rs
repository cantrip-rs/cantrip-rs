use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell with a single target" (CR 115.1): the spell has exactly one target, as it
/// was announced (CR 601.2c) - an unchosen "up to one" slot is none, the same object chosen twice is two.
fn you_cast_an_instant_or_sorcery_with_a_single_target(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    let chars = q.chars(*spell);
    if *player != q.controller(source) || !(chars.is(CardType::Instant) || chars.is(CardType::Sorcery)) {
        return None;
    }
    let item = targets::spell_or_last_known(q, *spell)?;
    if !targets::has_a_single_target(q, item) {
        return None;
    }
    Fired::about(Target::Object(*spell))
}

/// "You may copy it. If you do, those spells gain wither. You may choose new targets for the copy." The spell and every copy made of
/// it (one, or more with Twinning Staff) gain it together. None does if it can't be copied: that can't be chosen (CR 608.2d,
/// 614.17b).
fn copy_it_and_both_gain_wither(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    if g.ask(item.controller, RequestKind::May { source: item.object, purpose: Purpose::Ask(&COPY_IT) })? != Answer::Yes {
        return Ok(());
    }
    let copies = g.copy_spell_times(spell, item.controller, true, 1)?;
    if copies.is_empty() {
        return Ok(());
    }
    let wither = EffectKind::AddKeywords(Keywords::of(&[Keyword::Wither]));
    instruction(g, |g| {
        for gaining in std::iter::once(spell).chain(copies) {
            g.add_effect(item.object, gaining, wither, Duration::Indefinite);
        }
    });
    Ok(())
}

const COPY_IT: Question = Question::new("CopySpell", "copy the spell?", "Both spells gain wither, and you may choose new targets for the copy", "Copy it", "Don't");

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, you_cast_an_instant_or_sorcery_with_a_single_target),
        copy_it_and_both_gain_wither,
        "Whenever you cast an instant or sorcery spell with a single target, you may copy it. If you do, those spells gain wither. You may choose new targets for the copy.",
    )],
    ..oracle::SPINEROCK_TYRANT
};
