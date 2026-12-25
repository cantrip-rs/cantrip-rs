use cantrip_api::*;
use cantrip_mechanics::{choose, delayed, targets};
use cantrip_oracle as oracle;

/// The opponent of `you` an instant or sorcery spell "targets only a single opponent or a single permanent an opponent controls" for
/// (CR 115.1, 601.2c): every target it was announced with is that player, or is one permanent they control. An optional target
/// not chosen is no target (the ruling).
fn opponent_alone_targeted(q: &dyn Query, spell: ObjectId, you: PlayerId) -> Option<PlayerId> {
    let opponent = match targets::spell_targeting_only_one_object(q, spell) {
        Some((_, object)) => targets::permanent(q, object).then(|| q.controller(object))?,
        None => {
            let item = q.state().stack.iter().find(|i| i.kind == StackKind::Spell && i.object == spell)?;
            let mut chosen = q.state().targets(item).iter().filter(|&&target| target != Target::None);
            let player = chosen.next()?.player()?;
            chosen.all(|t| t.player() == Some(player)).then_some(player)?
        }
    };
    (opponent != you).then_some(opponent)
}

/// "When you next cast an instant or sorcery spell that targets only a single opponent or a single permanent an opponent controls":
/// about the spell, with the opponent the others are "other" than.
fn you_cast_a_spell_aimed_at_one_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = *event else { return None };
    let chars = q.chars(spell);
    if player != me.controller || !(chars.is(CardType::Instant) || chars.is(CardType::Sorcery)) {
        return None;
    }
    let opponent = opponent_alone_targeted(q, spell, player)?;
    Some(Fired { subject: Target::Object(spell), data: [u32::from(opponent.0), 0] })
}

/// "For each other opponent, choose that player or a permanent they control, copy that spell, and the copy targets the chosen player
/// or permanent" (CR 608.2d, 707.10): the spell as it last was on the stack if it has left it (CR 608.2h). The choice isn't a
/// target: anything of theirs may be chosen, and what the spell couldn't target gets no copy (the rulings).
fn copy_it_for_each_other_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let targeted = PlayerId(item.data[0] as u8);
    let others: Vec<PlayerId> = g.state().opponents(item.controller).filter(|&player| player != targeted).collect();
    let mut chosen = Vec::new();
    for player in others {
        let candidates = std::iter::once(Target::Player(player)).chain(g.permanents_of(player).into_iter().map(Target::Object)).collect();
        let label = "Choose an opponent or a permanent they control for a copy of the spell to target";
        chosen.extend(choose::one_target(g, item.controller, item.object, candidates, label)?);
    }
    g.copy_targeting_each(Target::Object(spell), item.controller, &chosen)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}, {T}"),
        delayed::watch_for_the_next::<0>,
        "{2}, {T}: When you next cast an instant or sorcery spell that targets only a single opponent or a single permanent an opponent controls this turn, for each other opponent, choose that player or a permanent they control, copy that spell, and the copy targets the chosen player or permanent.",
    )],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_aimed_at_one_opponent),
        copy_it_for_each_other_opponent,
        "When you next cast an instant or sorcery spell that targets only a single opponent or a single permanent an opponent controls this turn, for each other opponent, choose that player or a permanent they control, copy that spell, and the copy targets the chosen player or permanent.",
    )],
    ..oracle::ZEVLOR_ELTUREL_EXILE
};
