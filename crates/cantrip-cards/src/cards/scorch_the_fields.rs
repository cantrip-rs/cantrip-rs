use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Scorch the Fields deals 1 damage to each Human creature." The damage follows
/// whether or not the land was destroyed (CR 608.2c).
/// The word Human is read through the card's own rules text (CR 612), so a text-changing effect changes which creatures it hits.
fn destroy_land_and_damage_humans(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    g.end_sentence();
    let human = g.words(item.object).subtype(Subtype::Human);
    effects::damage_each_creature_where(g, item, 1, |g, id| g.chars(id).has_subtype(human));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], destroy_land_and_damage_humans),
    ..oracle::SCORCH_THE_FIELDS
};
