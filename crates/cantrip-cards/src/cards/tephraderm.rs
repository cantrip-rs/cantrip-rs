use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature deals damage to this creature" (CR 603.2, 120.3): `triggers::a_source_deals_damage_to_this` for a source that
/// is a creature permanent, or was one as it last existed (CR 109.2, 608.2h), which is the trigger's subject ("that creature").
fn creature_deals_damage_to_this(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let fired = triggers::a_source_deals_damage_to_this(q, source, event)?;
    prevention::is_a_creature_as_a_source(q, fired.subject.object()?).then_some(fired)
}

/// "Whenever a spell deals damage to this creature" (CR 603.2, 112.1): `triggers::a_source_deals_damage_to_this` for a source that is a
/// spell on the stack, not the source of an ability there. The spell is the trigger's subject ("that spell's controller").
fn spell_deals_damage_to_this(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let fired = triggers::a_source_deals_damage_to_this(q, source, event)?;
    let dealer = fired.subject.object()?;
    q.state().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == dealer).then_some(fired)
}

/// "This creature deals that much damage to that creature" (CR 120.3): the amount the trigger matched, to the creature that dealt it;
/// one that has left the battlefield is dealt none (CR 400.7).
fn that_much_to_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, item.subject, item.matched_damage_amount());
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::DAMAGE, creature_deals_damage_to_this),
            that_much_to_that_creature,
            "Whenever a creature deals damage to this creature, this creature deals that much damage to that creature.",
        )
        .damage_amount(),
        triggered(
            when(EventMask::DAMAGE, spell_deals_damage_to_this),
            effects::that_much_damage_to_subject_controller,
            "Whenever a spell deals damage to this creature, this creature deals that much damage to that spell's controller.",
        )
        .damage_amount(),
    ],
    ..oracle::TEPHRADERM
};
