use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const SACRIFICE: Question = Question::new(
    "SacrificeAttachedAura",
    "pay {2} and sacrifice an Aura attached to it?",
    "When you do, each other attacking creature you control gets a token copy of that Aura attached to it",
    "Pay {2} and sacrifice an Aura",
    "Don't",
);

/// "An Aura attached to Three Dog" (CR 303.4b, 109.2): any Aura attached to this creature, of which its payer can sacrifice only those
/// they control (CR 701.21a).
fn aura_attached_to_this(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.state().obj(id).attached_to == Some(asker.source) && q.chars(id).has_subtype(Subtype::Aura)
}

/// "You may pay {2} and sacrifice an Aura attached to Three Dog. When you sacrifice an Aura this way, ..." (CR 118.12, 603.12): both parts or
/// neither, and the Aura that was sacrificed is what the reflexive ability is about.
fn pay_and_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let asker = g.item_asker(item, item.controller);
    let auras: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| aura_attached_to_this(g, &asker, id)).collect();
    if !g.may_pay(asker, item.object, cost("{2}").and(sacrifice(1, aura_attached_to_this)), &SACRIFICE)? {
        return Ok(());
    }
    if let Some(aura) = auras.into_iter().find(|&id| g.obj(id).became.is_some()) {
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::Object(aura));
    }
    Ok(())
}

/// "For each other attacking creature you control, create a token that's a copy of that Aura attached to that creature" (CR 707.2, 303.4i,
/// 608.2h): the creatures attacking as this resolves, none of them targeted, and the Aura as it last was. The tokens enter together, and one
/// that can't enchant its creature is not created.
fn copy_the_aura_onto_the_others(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(aura) = item.subject else { return Ok(()) };
    let values = g.copiable_values(aura);
    let you = item.controller;
    let others = g.permanents_of(you).into_iter().filter(|&id| id != item.object && g.is_attacking(id));
    let copies: Vec<(Copiable, PlayerId, ObjectId)> = others.map(|id| (values, you, id)).collect();
    g.create_token_copies_attached(&copies)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        pay_and_sacrifice,
        "Whenever you attack, you may pay {2} and sacrifice an Aura attached to Three Dog. When you sacrifice an Aura this way, for each other attacking creature you control, create a token that's a copy of that Aura attached to that creature.",
    )],
    delayed: &[delayed_trigger(
        copy_the_aura_onto_the_others,
        "When you sacrifice an Aura this way, for each other attacking creature you control, create a token that's a copy of that Aura attached to that creature.",
    )],
    ..oracle::THREE_DOG_GALAXY_NEWS_DJ
};
