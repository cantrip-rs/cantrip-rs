use cantrip_api::*;
use cantrip_mechanics::history::tokens_created_with;
use cantrip_mechanics::{same_name, triggers};
use cantrip_oracle as oracle;

/// "Its controller creates a token that's a copy of that creature" (CR 707.2, 608.2h): the creature as it is or last was, and the player
/// who controls it or last did.
fn its_controller_creates_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    g.create_token_copies_of(g.copiable_values(creature), g.controller(creature), 1)?;
    Ok(())
}

/// "Whenever a nontoken creature leaves the battlefield" (CR 603.10a): any player's, as it last was there.
fn a_nontoken_creature_leaves(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if from.is(ZoneKind::Battlefield) && q.chars(*old).is(CardType::Creature) && !q.obj(*old).token =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Exile all tokens with the same name as that creature" (CR 201.2a, 608.2h): every player's, whatever made them. A creature with no
/// name shares it with nothing.
fn exile_all_tokens_of_its_name(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let named: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| g.obj(id).token && same_name(&*g, creature, id)).collect();
    g.exile_all(&named);
    Ok(())
}

/// "Exile all tokens created with this enchantment" (CR 607.2c): those its first ability created that are still on the battlefield,
/// looked for as this resolves. One created after it is missed (the ruling).
fn exile_all_tokens_created_with_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creator = AbilityRef { card: g.card_id(&CARD), index: 0 };
    g.exile_all(&tokens_created_with(&*g, g.linked(item), creator));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ZONE_CHANGE, triggers::a_nontoken_creature_enters),
            its_controller_creates_a_copy,
            "Whenever a nontoken creature enters, its controller creates a token that's a copy of that creature.",
        ),
        triggered(
            when(EventMask::ZONE_CHANGE, a_nontoken_creature_leaves),
            exile_all_tokens_of_its_name,
            "Whenever a nontoken creature leaves the battlefield, exile all tokens with the same name as that creature.",
        ),
        triggered(
            triggers::THIS_LEAVES,
            exile_all_tokens_created_with_it,
            "When this enchantment leaves the battlefield, exile all tokens created with this enchantment.",
        ),
    ],
    ..oracle::DUAL_NATURE
};
