use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "The next spell you cast this turn can be cast as though it had flash" (CR 601.3b, 702.8a): a permission the next spell uses up,
/// whether or not it needed it. "When you next cast a spell this turn, ..." (CR 603.7b) is a delayed triggered ability beside it.
fn flash_and_counters_for_the_next_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let any_spell = SpellsNamed::WithType(TypeSet::of(&CardType::ALL));
    g.add_player_effect(item.controller, item.object, EffectKind::NextSpellAsThoughFlash(any_spell), Duration::EndOfTurn);
    g.end_sentence();
    delayed::next_this_turn(g, item, 0, item.object);
    Ok(())
}

/// "When you next cast a spell" (CR 601.2i): about that spell, whose mana value is X.
fn you_cast_that_spell(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller => Fired::about(Target::Object(*spell)),
        _ => None,
    }
}

/// "Put X +1/+1 counters on up to one target creature, where X is the mana value of that spell" (CR 202.3e, 608.2h): of the spell on the
/// stack, X as chosen for it, or as it last was there.
fn put_its_mana_value_in_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(creature), Target::Object(spell)) = (targets::object(g, item, 0), item.subject) else { return Ok(()) };
    let x = g.mana_value(spell) as i32;
    g.add_counters(creature, CounterKind::PlusOne, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], flash_and_counters_for_the_next_spell),
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_that_spell),
        put_its_mana_value_in_counters,
        "When you next cast a spell this turn, put X +1/+1 counters on up to one target creature, where X is the mana value of that spell.",
    )
    .targets(&[targets::CREATURE.optional()])],
    ..oracle::RIDE_THE_AVALANCHE
};
