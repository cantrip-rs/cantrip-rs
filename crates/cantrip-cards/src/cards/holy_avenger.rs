use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{choose, statics};
use cantrip_oracle as oracle;

/// "Whenever equipped creature deals combat damage" (CR 510.2, 603.2c): to anything, and once however many it damaged at once.
fn equipped_creature_deals_combat_damage(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, amount, kind, .. } if kind.is_combat() && *amount > 0 && q.attached_to(source) == Some(*dealer) => {
            Fired::about(Target::Object(*dealer))
        }
        _ => None,
    }
}

/// "You may put an Aura card from your hand onto the battlefield attached to it" (CR 303.4f, 608.2d): "it" is the creature that dealt
/// the damage, and only an Aura that could legally enchant that creature may be chosen (the ruling). Asked whenever the hand has a
/// card (CR 400.2).
fn put_an_aura_attached_to_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let you = item.controller;
    let aura = g.words(item.object).subtype(Subtype::Aura);
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let mut eligible = Vec::new();
    for &card in &hand {
        if g.chars(card).has_subtype(aura) && g.could_enter_attached(card, you, creature) {
            eligible.push(card);
        }
    }
    let chosen = choose::cards_from(g, you, item.object, Purpose::PutOntoBattlefield, hand, eligible, 1, true)?;
    if let Some(&card) = chosen.first() {
        g.put_onto_battlefield_attached(card, you, creature)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::DAMAGE, equipped_creature_deals_combat_damage),
            put_an_aura_attached_to_that_creature,
            "Whenever equipped creature deals combat damage, you may put an Aura card from your hand onto the battlefield attached to it.",
        )
        .once_per_batch(),
        equip(mana("{2}{W}"), "Equip {2}{W}"),
    ],
    statics: &[static_ability(Layer::Ability, attached_object, statics::have_double_strike, "Equipped creature has double strike.")],
    ..oracle::HOLY_AVENGER
};
