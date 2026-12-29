use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyToCopy", "pay {cost} to create a token copy of a permanent you control?", "", "Pay {cost}", "Don't pay");

/// "Whenever you cast an Artificer or artifact spell" (CR 603.2, 205.3m): once for a spell that is both; the creature type is read through
/// the words of this card's text (CR 612.2).
fn you_cast_an_artificer_or_artifact_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && {
                let chars = q.chars(*spell);
                chars.is(CardType::Artifact) || chars.has_subtype(q.words(me.source).subtype(Subtype::Artificer))
            } =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Create a token that's a copy of target permanent you control, except it's a 5/5 artifact creature in addition to its other types and
/// has haste. Sacrifice it at the beginning of the next end step." (CR 707.2, 707.9b, 603.7)
fn five_five_artifact_creature_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g
        .copiable_values(permanent)
        .with_type(CardType::Artifact)
        .with_type(CardType::Creature)
        .sized(5, 5)
        .with_keyword(Keyword::Haste);
    let tokens = g.create_token_copies_of(values, item.controller, 1)?;
    g.end_sentence();
    delayed::at_next_end_step_about(g, item, 1, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_an_artificer_or_artifact_spell),
            effects::you_get_energy::<1>,
            "Whenever you cast an Artificer or artifact spell, you get {E} (an energy counter).",
        ),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, Cost::pay_energy(3), &PAY),
            "At the beginning of combat on your turn, you may pay {E}{E}{E}. When you do, create a token that's a copy of target permanent you control, except it's a 5/5 artifact creature in addition to its other types and has haste. Sacrifice it at the beginning of the next end step.",
        ),
    ],
    delayed: &[
        delayed_trigger(
            five_five_artifact_creature_copy,
            "When you do, create a token that's a copy of target permanent you control, except it's a 5/5 artifact creature in addition to its other types and has haste. Sacrifice it at the beginning of the next end step.",
        )
        .targets(&[targets::PERMANENT_YOU_CONTROL]),
        copy::SACRIFICE_IT_AT_END_STEP,
    ],
    ..oracle::SAHEELI_RADIANT_CREATOR
};
