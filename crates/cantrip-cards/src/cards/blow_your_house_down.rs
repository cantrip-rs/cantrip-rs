use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Up to three target creatures can't block this turn. Destroy any of them that are Walls." (CR 608.2b, 608.2c, 701.8a): the
/// targets still legal can't block; then those of them that are Walls, a word of this text (CR 612.2), are destroyed together.
fn blow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let wall = g.words(item.object).subtype(Subtype::Wall);
    let them = targets::legal_objects(g, item);
    effects::each_target_cant_block_this_turn(g, item)?;
    g.end_sentence();
    let walls: Vec<ObjectId> = them.into_iter().filter(|&id| g.chars(id).has_subtype(wall)).collect();
    g.destroy_all(&walls);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.between(0, 3)], blow), ..oracle::BLOW_YOUR_HOUSE_DOWN };
