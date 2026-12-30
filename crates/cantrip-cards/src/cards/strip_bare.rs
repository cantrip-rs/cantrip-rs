use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Destroy all Auras and Equipment attached to target creature." (CR 701.8a, 301.5, 303.4): every Aura and Equipment attached to the
/// creature as this resolves, whoever controls it, is destroyed at once; the creature itself is not. The subtypes are read through the
/// words of this spell (CR 612.1).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let kinds = [Subtype::Aura, Subtype::Equipment].map(|kind| g.words(item.object).subtype(kind));
    let attached = |&id: &ObjectId| g.attached_to(id) == Some(creature) && kinds.iter().any(|&kind| g.chars(id).has_subtype(kind));
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(attached).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::STRIP_BARE
};
