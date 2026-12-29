use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy all creatures and all permanents attached to creatures." (CR 701.8a, 301.5, 303.4): every creature and every permanent
/// attached to one, whoever controls it, is found before anything is destroyed, and they are all destroyed at the same time (the
/// ruling). "Permanents attached to creatures" names no kind: an Aura, an Equipment or anything else attached to a creature.
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creature = |id: ObjectId| g.chars(id).is(CardType::Creature);
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| creature(id) || g.attached_to(id).is_some_and(creature)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::END_HOSTILITIES
};
