use cantrip_api::*;
use cantrip_mechanics::{attach, choose, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever Cass or another creature you control dies, if it was enchanted or equipped" (CR 603.4, 603.10a): asked of the creature as
/// it last was on the battlefield, so the answer is the same as the ability resolves.
fn an_enchanted_or_equipped_creature_of_yours_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_or_another_creature_you_control_dies(q, me, event)?;
    match event {
        Event::ZoneChange { old, .. } if attach::is_enchanted_or_equipped(q, *old) => Fired::about(Target::Object(*old)),
        _ => None,
    }
}

/// The Auras that were attached to `creature` as it died, as the cards they became (CR 400.7f): those that went with it and those the
/// state-based action put away after it (CR 704.5m).
fn auras_that_were_attached(g: &dyn Game, creature: ObjectId) -> Vec<ObjectId> {
    let mut auras: Vec<ObjectId> = Vec::new();
    for r in g.events() {
        if let Event::ZoneChange { old, enchanted_left: Some(left), .. } = r.event {
            if left == creature && !auras.contains(&old) {
                auras.push(old);
            }
        }
    }
    auras.into_iter().flat_map(|aura| g.found_aura_after_enchanted_left(aura, creature)).collect()
}

/// "Return any number of Aura cards that were attached to it from your graveyard to the battlefield attached to target creature, then
/// attach any number of Equipment that were attached to it to that creature." Only what can legally be attached to the target may be
/// chosen (CR 303.4j, 301.5c, the ruling); the Equipment may be anyone's, and keeps its controller.
fn avenge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(died), Some(target)) = (item.subject.object(), targets::object(g, item, 0)) else { return Ok(()) };
    let you = item.controller;
    let aura = g.words(item.object).subtype(Subtype::Aura);
    let mut cards = auras_that_were_attached(g, died);
    cards.retain(|&card| g.obj(card).zone == Zone::graveyard(you) && g.chars(card).has_subtype(aura));
    let mut able = Vec::new();
    for &card in &cards {
        if g.could_enter_attached(card, you, target) {
            able.push(card);
        }
    }
    let count = count_u32(cards.len());
    let returning = choose::cards_from_kind(g, you, item.object, Purpose::PutOntoBattlefield, "Aura", cards, able, count, true)?;
    let returning: Vec<(ObjectId, PlayerId, ObjectId)> = returning.into_iter().map(|card| (card, you, target)).collect();
    g.put_all_onto_battlefield_attached(&returning)?;
    g.end_sentence();
    let equipment: Vec<ObjectId> = attach::equipment_last_attached_to(g, died).into_iter().filter(|&id| targets::permanent(g, id)).collect();
    let movable: Vec<ObjectId> = equipment.iter().copied().filter(|&id| g.can_attach(id, target)).collect();
    let count = count_u32(movable.len());
    let moving = choose::cards_from_kind(g, you, item.object, Purpose::Attach, "Equipment", equipment, movable, count, true)?;
    attach::attach_together(g, &moving, target)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, an_enchanted_or_equipped_creature_of_yours_dies),
        avenge,
        "Whenever Cass or another creature you control dies, if it was enchanted or equipped, return any number of Aura cards that were attached to it from your graveyard to the battlefield attached to target creature, then attach any number of Equipment that were attached to it to that creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CASS_HAND_OF_VENGEANCE
};
