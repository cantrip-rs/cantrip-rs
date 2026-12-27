use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Destroy all creatures. For each nontoken creature destroyed this way, you create a tapped Treasure token." The nontoken
/// creatures are told apart before anything is destroyed, since a token is gone once it leaves the battlefield (CR 111.7, 704.5d);
/// the count is the ones that really left (CR 608.2c), so an indestructible creature makes no Treasure.
fn destroy_all_creatures_then_tapped_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let nontoken: Vec<ObjectId> = creatures.iter().copied().filter(|&id| !g.state().obj(id).token).collect();
    let left = g.destroy_all(&creatures);
    let destroyed = left.permanents().iter().filter(|id| nontoken.contains(id)).count() as u32;
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, destroyed, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_creatures_then_tapped_treasures),
    ..oracle::BLOOD_MONEY
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
