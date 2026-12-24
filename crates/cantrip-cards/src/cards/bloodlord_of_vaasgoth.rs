use cantrip_api::*;
use cantrip_mechanics::bloodthirst::bloodthirst;
use cantrip_oracle as oracle;

/// "Whenever you cast a Vampire creature spell" (CR 601.2i, 603.2): a creature spell its controller casts that is a Vampire on the
/// stack, Vampire read through the words of this card's text (CR 612.2). The spell is the trigger's subject ("it").
fn vampire_creature_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller
                && q.chars(*spell).is(CardType::Creature)
                && q.chars(*spell).has_subtype(q.words(me.source).subtype(Subtype::Vampire)) =>
        {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// "It gains bloodthirst 3": the spell has the ability for as long as it is on the stack, and so does the permanent it becomes (CR
/// 400.7a), which therefore enters with the counters.
fn it_gains_bloodthirst(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    g.add_effect(item.object, spell, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    delayed: &[bloodthirst::<3>()],
    abilities: &[
        bloodthirst::<3>(),
        triggered(
            when_asked(EventMask::SPELL_CAST, vampire_creature_spell_you_cast),
            it_gains_bloodthirst,
            "Whenever you cast a Vampire creature spell, it gains bloodthirst 3.",
        ),
    ],
    ..oracle::BLOODLORD_OF_VAASGOTH
};
