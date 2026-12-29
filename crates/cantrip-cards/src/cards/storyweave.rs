use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// Whether an enchantment creature has entered under `player`'s control since the record numbered `since`, as it entered (CR
/// 603.6a, 614.12): the "next time" the effect applies to is over once one has.
fn one_has_entered_since(q: &dyn Query, player: PlayerId, since: u32) -> bool {
    q.history()
        .select(EventQuery::kind(EventMask::ENTERED).after(since.saturating_sub(1)))
        .any(|record| {
            matches!(record.event, Event::Entered { controller, types, .. }
                if controller == player && types.has(CardType::Enchantment) && types.has(CardType::Creature))
        })
}

/// "The next time one or more enchantment creatures you control enter this turn" (CR 614.1c, 614.12, 603.2c): those entering
/// together all get the counters, and the history records none of them until they have entered; the value is the record the
/// effect was made at.
fn an_enchantment_creature_of_yours_enters_next(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    let Proposal::ZoneChange(z) = proposal else { return false };
    z.to.is(ZoneKind::Battlefield)
        && z.controller == asker.controller
        && q.chars(z.object).is(CardType::Enchantment)
        && q.chars(z.object).is(CardType::Creature)
        && !one_has_entered_since(q, asker.controller, q.replacement_value())
}

/// "Each enters with two additional +1/+1 counters on it" (CR 122.6).
fn two_additional_counters(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += 2;
    }
}

/// "Put two lore counters on target Saga you control. The next time ..." (CR 122.1, 715.2a, 611.2): the lore counters first; the
/// effect outlasts the spell until end of turn.
fn lore_then_next_enchantment_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(saga) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(saga, CounterKind::Lore, 2);
    g.end_sentence();
    let value = g.history().head();
    let rule = EffectKind::ReplacementRule { card: item.ability.card, index: 0, value, player: None };
    g.add_player_effect(item.controller, item.object, rule, Duration::EndOfTurn);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(effects::two_plus_one_counters_on_target, "Put two +1/+1 counters on target creature you control.")
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    mode(lore_then_next_enchantment_creatures, "Put two lore counters on target Saga you control. The next time one or more enchantment creatures you control enter this turn, each enters with two additional +1/+1 counters on it.")
        .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Saga) }>)]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        an_enchantment_creature_of_yours_enters_next,
        two_additional_counters,
        "each enters with two additional +1/+1 counters",
    )
    .text("each enters with two additional +1/+1 counters on it.")],
    ..oracle::STORYWEAVE
};
