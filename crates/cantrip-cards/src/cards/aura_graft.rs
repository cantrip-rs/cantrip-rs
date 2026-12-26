use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Target Aura that's attached to a permanent" (CR 115.1, 303.4): not one attached to a player.
fn aura_attached_to_a_permanent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id)
        && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Aura))
        && q.obj(id).attached_to.is_some_and(|host| targets::permanent(q, host)))
}

/// "Gain control of target Aura that's attached to a permanent. Attach it to another permanent it can enchant." (CR 611.2a, 613.1b,
/// 701.3a): the permanent is chosen as this resolves, by the caster, and is no target. With no other permanent it can enchant, the
/// Aura stays where it is (CR 701.3b) and the caster controls it all the same.
fn graft(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(aura) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, aura, item.controller, Duration::Indefinite);
    g.end_sentence();
    // "Another permanent it can enchant" (CR 303.4j): what its enchant ability and every other effect allow, read of its new controller.
    let others: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&host| g.obj(aura).attached_to != Some(host) && g.can_attach_to(aura, host)).collect();
    let one = select::Selection::new(select::as_many_as_can(1)).called("permanent");
    if let Some(&host) = choose::select(g, item.controller, item.object, Purpose::Choose, others, one)?.first() {
        instruction(g, |g| {
            g.attach(aura, host);
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(aura_attached_to_a_permanent)], graft),
    ..oracle::AURA_GRAFT
};
