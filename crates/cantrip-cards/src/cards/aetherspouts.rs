use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "For each attacking creature, its owner puts it on their choice of the top or bottom of their library": the creatures attacking
/// as the spell resolves, whoever controls them, all at once (`library::owners_put_each_on_top_or_bottom`).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attackers: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.is_attacking(id)).collect();
    library::owners_put_each_on_top_or_bottom(g, item.object, &attackers)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::AETHERSPOUTS
};
