use cantrip_api::*;
use cantrip_mechanics::{lands, statics, triggers};
use cantrip_oracle as oracle;

/// The ability the token has by the copy's exception (CR 707.9a). Not a card anyone plays: a definition for it to be referred to by.
pub static EXCEPTION: CardDef = CardDef {
    name: "Hofri Ghostforge (copy exception)",
    abilities: &[triggered(
        triggers::THIS_LEAVES,
        return_the_exiled_card,
        "When this token leaves the battlefield, return the exiled card to its owner's graveyard.",
    )],
    ..CardDef::BLANK
};

/// The token's exception ability, as the link to the card exiled for it is kept (CR 607.2a, 607.3).
fn exception_of(g: &dyn Game, token: ObjectId) -> Linked {
    let exception = g.card_id(&EXCEPTION);
    Linked { object: token, text: g.linked_card(exception), acquired: g.state().copy_acquired(token, exception) }
}

/// "Exile it. If you do, create a token that's a copy of that creature, except it's a Spirit in addition to its other types and it has
/// [the exception's ability]" (CR 608.2h, 707.9a-b): the creature as it last was on the battlefield. A card that has left the graveyard
/// isn't exiled, and then there is no token. Each token of a doubled creation is linked to the card (the ruling): the first holds it, and
/// the others remember the first.
fn exile_it_for_a_spirit_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let spirit = g.words(item.object).subtype(Subtype::Spirit);
    let ability = AbilityRef { card: g.card_id(&EXCEPTION), index: 0 };
    let values = g.copiable_values(creature).with_subtype(spirit).with_ability(ability);
    let mut exiled = g.exile_all(&g.found_all_after_move(creature));
    exiled.retain(|&card| g.obj(card).zone.is(ZoneKind::Exile));
    if exiled.is_empty() {
        return Ok(());
    }
    let tokens = g.create_token_copies_of(values, item.controller, 1)?;
    let Some((&first, others)) = tokens.split_first() else { return Ok(()) };
    g.link_exiled(&exiled, exception_of(g, first));
    for &token in others {
        g.remember_chosen_object(exception_of(g, token), first);
    }
    Ok(())
}

/// "Return the exiled card to its owner's graveyard" (CR 607.2a): the card exiled as this token was created, if it is still in exile. A
/// copy of the token has the ability and no such card (the ruling).
fn return_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let by = g.linked(item);
    let holder = g.state().chosen_object(by).map_or(by, |first| Linked { object: first, ..by });
    let exiled = g.exiled_with(holder);
    g.put_into_graveyard(&exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            statics::your_of_subtype::<{ lands::sub(Subtype::Spirit) }>,
            statics::have_trample_and_haste,
            "Spirits you control get +1/+1 and have trample and haste.",
        ),
        static_ability(
            Layer::PtModify,
            statics::your_of_subtype::<{ lands::sub(Subtype::Spirit) }>,
            statics::plus_pt::<1, 1>,
            "Spirits you control get +1/+1 and have trample and haste.",
        )
        .continues(),
    ],
    abilities: &[triggered(
        triggers::ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES_ABOUT_IT,
        exile_it_for_a_spirit_copy,
        "Whenever another nontoken creature you control dies, exile it. If you do, create a token that's a copy of that creature, except it's a Spirit in addition to its other types and it has \"When this token leaves the battlefield, return the exiled card to its owner's graveyard.\"",
    )],
    ..oracle::HOFRI_GHOSTFORGE
};

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
