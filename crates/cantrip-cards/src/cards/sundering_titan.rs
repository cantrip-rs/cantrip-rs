use cantrip_api::*;
use cantrip_mechanics::{choose, lands::BASIC_LAND_TYPES, select, triggers};
use cantrip_oracle as oracle;

/// "Choose a land of each basic land type, then destroy those lands" (CR 608.2c, 608.2d, 701.8a): the lands are not targeted. As the
/// ability resolves its controller chooses, for each basic land type in turn, one land of that type on the battlefield, whoever
/// controls it, or none where no land has the type. A land with several of the types can be the choice for each. Once all are
/// chosen they are destroyed together.
fn choose_a_land_of_each_basic_type_then_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    for subtype in BASIC_LAND_TYPES {
        let of_type: Vec<ObjectId> = lands.iter().copied().filter(|&id| g.chars(id).has_subtype(subtype)).collect();
        if of_type.is_empty() {
            continue;
        }
        let rule = select::Selection::of(select::exactly(1), &[select::LAND]).called("land of that basic land type");
        for land in choose::select(g, item.controller, item.object, Purpose::Destroy, of_type, rule)? {
            if !chosen.contains(&land) {
                chosen.push(land);
            }
        }
    }
    if !chosen.is_empty() {
        g.destroy_all(&chosen);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_LEAVES,
        choose_a_land_of_each_basic_type_then_destroy,
        "When this creature enters or leaves the battlefield, choose a land of each basic land type, then destroy those lands.",
    )],
    ..oracle::SUNDERING_TITAN
};
