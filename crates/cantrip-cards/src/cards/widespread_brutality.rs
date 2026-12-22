use cantrip_api::*;
use cantrip_mechanics::amass::amass_army;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Amass Zombies 2, then the Army you amassed deals damage equal to its power to each non-Army creature." (CR 701.47a, 701.47c,
/// 120.3e): the Army chosen for the counters is the source, with its power after them, and every other Army is spared, whoever
/// controls it. All the damage is dealt at once.
fn amass_then_the_army_deals_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(army) = amass_army(g, item.controller, item.object, &tokens::ZOMBIE_ARMY, Subtype::Zombie, 2)? else { return Ok(()) };
    let power = targets::power_or_last_known(g, army).max(0) as u32;
    let spared = g.words(item.object).subtype(Subtype::Army);
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !g.chars(id).has_subtype(spared))
        .map(|id| (army, Target::Object(id), power))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[], amass_then_the_army_deals_damage),
    ..oracle::WIDESPREAD_BRUTALITY
};
