use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Instant or sorcery card with mana value 1 from your graveyard" (CR 115.1, 202.3).
fn instant_or_sorcery_with_mana_value_1(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Instant, CardType::Sorcery]) && matches!(t, Target::Object(id) if q.mana_value(id) == 1)
}

/// "Exile up to one target ... If a card is exiled this way, that creature gains [the ability]" (CR 608.2b-c, 611.2a): the creature that
/// entered gains it for as long as it is on the battlefield, and nothing is gained when no card was exiled. "The exiled card" of the ability
/// gained is the one this resolution exiled (CR 607.2a): it is linked to that grant alone, so a creature that gained the
/// ability twice has two, each with a card of its own.
fn exile_and_grant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    if !g.obj(exiled).zone.is(ZoneKind::Exile) {
        return Ok(());
    }
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if !g.obj(creature).zone.is(ZoneKind::Battlefield) {
        return Ok(());
    }
    let copies_it = AbilityRef::delayed(item.ability.card, 0);
    g.add_effect(item.object, creature, EffectKind::AddAbility(copies_it), Duration::Indefinite);
    let grants = g.state().effects.iter().filter(|e| e.kind == EffectKind::AddAbility(copies_it));
    let Some(stamp) = grants.map(|e| e.timestamp).max() else { return Ok(()) };
    // One its own effect gave Massimo, printed within its own text, is of that text (CR 607.1a).
    let by = if creature == item.object {
        g.text_linked(creature)
    } else {
        Linked { object: creature, text: g.linked_card(copies_it.card), acquired: Acquired { by: AcquiredBy::Grant, stamp, ..Acquired::OWN } }
    };
    g.link_exiled(&[exiled], by);
    Ok(())
}

/// "Copy the exiled card. You may cast the copy without paying its mana cost" (CR 707.12, 608.2g): the card linked to this instance of the
/// ability, which stays in exile, so every hit copies it again. Nothing if it has left exile.
fn cast_a_copy_of_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let by = g.linked(item);
    let Some(&card) = g.exiled_with(by).first() else { return Ok(()) };
    copy::may_cast_a_copy_without_paying(g, item.controller, card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ENTERS,
        exile_and_grant,
        "Whenever Massimo or another creature you control enters, exile up to one target instant or sorcery card with mana value 1 from your graveyard. If a card is exiled this way, that creature gains \"Whenever this creature deals combat damage to a player, copy the exiled card. You may cast the copy without paying its mana cost.\"",
    )
    .targets(&[target(instant_or_sorcery_with_mana_value_1).optional()])],
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        cast_a_copy_of_the_exiled_card,
        "Whenever this creature deals combat damage to a player, copy the exiled card. You may cast the copy without paying its mana cost.",
    )],
    ..oracle::MASSIMO_THE_MAGICIAN
};
