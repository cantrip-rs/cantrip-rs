use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "You may cast target creature card in a graveyard this turn. When you cast it this turn, this creature gains all activated
/// abilities of that card until end of turn." (CR 601.3, 603.7): the card stays where it is, under the usual costs and timing,
/// and a delayed triggered ability watches it.
fn may_cast_target_and_watch_for_the_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    effects::may_cast_first_target_this_turn(g, item)?;
    g.end_sentence();
    g.delayed_trigger(DelayedWhen::WatchingThisTurn, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::Object(card));
    Ok(())
}

/// "When you cast it this turn" (CR 603.7c, 400.7): the watched card became the spell its caster, who controls this ability,
/// cast.
fn you_cast_the_watched_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.found_after_move(me.source) == Some(*spell) => {
            Fired::about(Target::Object(me.source))
        }
        _ => None,
    }
}

/// "This creature gains all activated abilities of that card until end of turn" (CR 611.2c): those of the card as it last was in
/// the graveyard (the ruling). Nothing is gained by a Lich that has left the battlefield (CR 400.7).
fn gain_the_activated_abilities_of_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = item.subject.object() {
        g.gains_activated_abilities_of(item.object, item.object, card, None, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        may_cast_target_and_watch_for_the_cast,
        "{1}: You may cast target creature card in a graveyard this turn. When you cast it this turn, this creature gains all activated abilities of that card until end of turn.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_the_watched_card),
        gain_the_activated_abilities_of_that_card,
        "When you cast it this turn, this creature gains all activated abilities of that card until end of turn.",
    )],
    ..oracle::HAVENGUL_LICH
};
