use cantrip_api::*;
use cantrip_mechanics::{delayed, replacements, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell that targets a creature you control" (CR 603.2, 601.2c): the spell is what the
/// ability is about.
fn you_cast_an_instant_or_sorcery_at_your_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, .. } = event else { return None };
    triggers::you_cast_a_spell_that_targets_a_creature_you_control(q, me, event)
        .filter(|_| q.chars(*spell).is(CardType::Instant) || q.chars(*spell).is(CardType::Sorcery))
        .and_then(|_| Fired::about(Target::Object(*spell)))
}

/// "Exile that card instead of putting it into your graveyard as it resolves" (CR 614.1a, 608.2n): the card going to your
/// graveyard as the last step of its resolution. A countered spell doesn't resolve (CR 701.6a), a copy is no card (CR 707.10), a
/// card another player owns goes to their graveyard, and one that already goes elsewhere isn't stopped.
fn it_would_go_to_your_graveyard_as_it_resolves(_: &dyn Query, asker: &Asker, spell: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.object == spell && z.is_card && z.to.is(ZoneKind::Graveyard) && z.to.player == asker.controller && z.reason == ZoneReason::Resolve)
}

/// "If you do, return it to your hand at the beginning of the next end step." (CR 603.7, 603.7c): made only once this effect
/// has exiled the card (CR 616.1), about the card it became in exile, so one that leaves exile first is a new object that stays
/// where it went (CR 400.7).
fn return_it_later(g: &mut dyn Game, asker: &Asker, spell: ObjectId, _: &[Replaced]) -> Vec<Together> {
    if let Some(card) = g.obj(spell).became.filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)) {
        let this = g.card_id(&CARD);
        g.delayed_trigger_about(DelayedWhen::Step { step: Step::End, on_turn_of: None }, asker.source, asker.controller, AbilityRef::delayed(this, 0), &[card]);
    }
    Vec::new()
}

/// Makes the replacement about the spell the ability is about, while it is still on the stack (CR 611.2c): it and the delayed
/// ability take effect though Feather leaves (the ruling).
fn exile_it_as_it_resolves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let effect = EffectKind::Replacement { card: item.ability.card, index: 0, to: Target::None, into: Target::None, value: 0 };
    g.add_effect(item.object, spell, effect, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_an_instant_or_sorcery_at_your_creature),
        exile_it_as_it_resolves,
        "Whenever you cast an instant or sorcery spell that targets a creature you control, exile that card instead of putting it into your graveyard as it resolves. If you do, return it to your hand at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::return_carried_to_hand, "Return it to your hand at the beginning of the next end step.")],
    granted_replacements: &[granted_replacement(ReplacementKind::ZoneChange, it_would_go_to_your_graveyard_as_it_resolves, replacements::exile_instead_apply_granted, "exiled instead of put into your graveyard")
        .then(return_it_later)
        .text("Exile that card instead of putting it into your graveyard as it resolves. If you do, return it to your hand at the beginning of the next end step.")],
    ..oracle::FEATHER_THE_REDEEMED
};
