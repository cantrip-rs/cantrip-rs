use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever you cast a spell that targets only a single artifact or creature you control" (CR 115.1, 601.2c, 603.2): every
/// target of the spell is that one permanent, an artifact or creature of its caster's as the spell is cast. The permanent is
/// the trigger's subject, so a later change of the spell's target changes nothing (its ruling).
fn you_cast_a_spell_aimed_only_at_your_artifact_or_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (_, player, only) = triggers::spell_cast_targeting_only_one_permanent(q, event)?;
    let chars = q.chars(only);
    let meant = player == me.controller
        && q.controller(only) == me.controller
        && (chars.is(CardType::Artifact) || chars.is(CardType::Creature));
    meant.then_some(Target::Object(only)).and_then(Fired::about)
}

/// "Create a token that's a copy of that artifact or creature, except it's not legendary" (CR 707.2, 707.9b, 111.1): its
/// copiable values, as it last existed if it has left the battlefield (CR 608.2h).
fn create_a_nonlegendary_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = item.subject.object() else { return Ok(()) };
    let values = g.copiable_values(permanent).nonlegendary();
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_aimed_only_at_your_artifact_or_creature),
        create_a_nonlegendary_copy,
        "Whenever you cast a spell that targets only a single artifact or creature you control, create a token that's a copy of that artifact or creature, except it's not legendary.",
    )],
    ..oracle::VESUVAN_DUPLIMANCY
};
