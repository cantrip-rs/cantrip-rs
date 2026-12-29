use cantrip_api::*;
use cantrip_mechanics::{choose, damage_target, targets};
use cantrip_oracle as oracle;

/// "Sacrifice any number of creatures. Last-Ditch Effort deals that much damage to any target." (CR 608.2d, 701.21a, 120.3): the
/// creatures are chosen as the spell resolves, none included, and sacrificed together; the damage is the number that really
/// were. A spell whose one target has become illegal does not resolve, so nothing is sacrificed (CR 608.2b).
fn sacrifice_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let eligible: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let chosen = choose::any_number_of(g, you, item.object, Purpose::Sacrifice, "", eligible.clone(), eligible)?;
    let sacrificed = g.sacrifice(you, &chosen).count();
    g.end_sentence();
    damage_target(g, item, 0, sacrificed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], sacrifice_then_damage), ..oracle::LAST_DITCH_EFFORT };
