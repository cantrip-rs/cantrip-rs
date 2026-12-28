use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters, create a token that's a copy of target nontoken creature."
fn create_token_thats_copy_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(original) = targets::object(g, item, 0) else { return Ok(()) };
    g.create_token_copies(original, item.controller, 1)?;
    Ok(())
}

/// "The token" of the two abilities linked to the one that creates it (CR 607.1, 607.2c): each token that ability created, asked
/// of the history, wherever it is now. A token doubler, a copy of the ability or a Squirrel of Chatterfang's makes them several,
/// and what is said of the token is said of each (Anointed Procession's 2017-04-18 and Chatterfang's 2021-06-18 rulings). An
/// ability a copy or grant effect gave the object later is not linked to it (CR 607.5).
fn the_token(q: &dyn Query, by: Linked) -> Vec<ObjectId> {
    q.history().tokens_created_by(by, AbilityRef { card: q.card_id(&CARD), index: 0 }).collect()
}

/// "When this enchantment leaves the battlefield, exile the token": those still on the battlefield, together.
fn exile_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tokens: Vec<ObjectId> = the_token(g, g.linked(item)).into_iter().filter(|&id| targets::permanent(g, id)).collect();
    g.exile_all(&tokens);
    Ok(())
}

/// "When the token leaves the battlefield" (CR 603.6c, 603.10a): for each of the tokens (`the_token`), as it leaves. One that a
/// card has mutated over is a token no longer (CR 731.2d), but still the object the linked ability created (CR 607.1, 731.2c).
fn when_token_leaves_battlefield(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if from.is(ZoneKind::Battlefield)
                && (q.obj(*old).token || q.state().merge_of(*old).is_some())
                && the_token(q, q.linked_to(asker)).contains(old) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "At the beginning of your upkeep, sacrifice this enchantment unless you pay {U}{U}."
fn sacrifice_unless_pay_uu(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, cost("{U}{U}"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
                triggers::THIS_ENTERS,
                create_token_thats_copy_target,
                "When this enchantment enters, create a token that's a copy of target nontoken creature.",
            )
            .targets(&[targets::NONTOKEN_CREATURE]),
        triggered(
            triggers::THIS_LEAVES,
            exile_token,
            "When this enchantment leaves the battlefield, exile the token.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, when_token_leaves_battlefield),
            effects::sacrifice_self,
            "When the token leaves the battlefield, sacrifice this enchantment.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_unless_pay_uu,
            "At the beginning of your upkeep, sacrifice this enchantment unless you pay {U}{U}.",
        ),
    ],
    ..oracle::DANCE_OF_MANY
};
