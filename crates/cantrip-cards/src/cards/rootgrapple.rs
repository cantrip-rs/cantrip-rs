use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target noncreature permanent. If you control a Treefolk, draw a card." (CR 701.8a, 608.2c): the destruction, then the check
/// for a Treefolk you control as the spell resolves, after it.
fn destroy_target_noncreature_permanent_then_draw_if_you_control_a_treefolk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    let treefolk_word = g.words(item.object).subtype(Subtype::Treefolk);
    let treefolk = g.permanents_of(item.controller).into_iter().any(|id| g.chars(id).has_subtype(treefolk_word));
    if treefolk {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONCREATURE_PERMANENT], destroy_target_noncreature_permanent_then_draw_if_you_control_a_treefolk),
    ..oracle::ROOTGRAPPLE
};
