use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_hand, effects, replacements, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts an instant or sorcery spell from their hand" (CR 603.2): about the spell.
fn an_instant_or_sorcery_is_cast_from_hand(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if cast_from_your_hand(q, *spell, *player) => {
            let chars = q.chars(*spell);
            if chars.is(CardType::Instant) || chars.is(CardType::Sorcery) { Fired::about(Target::Object(*spell)) } else { None }
        }
        _ => None,
    }
}

/// "Exile it instead of putting it into a graveyard as it resolves" (CR 614.1a, 611.2c): an effect about that spell, for as long as
/// it is on the stack.
fn exile_it_as_it_resolves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let effect = EffectKind::Replacement { card: item.ability.card, index: 0, to: Target::None, into: Target::None, value: 0 };
    g.add_effect(item.object, spell, effect, Duration::Indefinite);
    Ok(())
}

/// The spell's card going to a graveyard as the last step of its resolution (CR 608.2n); one countered, by an effect or by the
/// game rules for want of a legal target, goes to the graveyard as usual.
fn it_would_go_to_a_graveyard_as_it_resolves(_: &dyn Query, _: &Asker, spell: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.object == spell && z.is_card && z.to.is(ZoneKind::Graveyard) && z.reason == ZoneReason::Resolve)
}

/// It is exiled with this artifact (CR 607.2b).
fn exile_it_with_this(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    replacements::exile_instead_linked_apply(q, asker, proposal);
}

/// "If there are four or more cards exiled with this artifact" (CR 603.4, 607.2b).
fn four_or_more_exiled(q: &dyn Query, asker: &Asker) -> bool {
    q.exiled_with(q.linked_to(asker)).len() >= 4
}

/// "Choose one of them at random. You may cast it without paying its mana cost" (CR 608.2g, 118.9).
fn cast_one_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.exiled_with(g.linked(item));
    let picked = g.choose_at_random(cards.len());
    if let Some(&card) = cards.get(picked) {
        effects::may_cast_without_paying(g, item.controller, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::SPELL_CAST, an_instant_or_sorcery_is_cast_from_hand),
            exile_it_as_it_resolves,
            "Imprint \u{2014} Whenever a player casts an instant or sorcery spell from their hand, exile it instead of putting it into a graveyard as it resolves.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            cast_one_at_random,
            "At the beginning of your upkeep, if there are four or more cards exiled with this artifact, choose one of them at random. You may cast it without paying its mana cost.",
        )
        .condition(four_or_more_exiled),
    ],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        it_would_go_to_a_graveyard_as_it_resolves,
        exile_it_with_this,
        "exiled instead of put into a graveyard",
    )
    .text("exile it instead of putting it into a graveyard as it resolves.")],
    ..oracle::RIVER_SONGS_DIARY
};
