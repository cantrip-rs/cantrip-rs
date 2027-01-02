use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Target non-Swamp land" (CR 115.1): judged again as the spell resolves. "Swamp" is a word of the spell's text (CR 612.2).
fn non_swamp_land(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::land_filter(q, asker, t) && matches!(t, Target::Object(id) if !q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Swamp)))
}

/// "Destroy target non-Swamp land. If that land was nonbasic, Choking Sands deals 2 damage to the land's controller." (CR 608.2h):
/// the land's supertypes and controller are read from its last known state once it is destroyed.
fn destroy_and_two_if_nonbasic(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = destroy_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    if !g.chars(land).supertypes.basic {
        g.damage(item.object, Target::Player(g.controller(land)), 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(non_swamp_land)], destroy_and_two_if_nonbasic),
    ..oracle::CHOKING_SANDS
};
