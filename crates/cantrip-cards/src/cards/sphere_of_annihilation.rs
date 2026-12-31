use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile this artifact, all creatures and planeswalkers with mana value less than or equal to the number of void counters on
/// it, and all creature and planeswalker cards in graveyards with mana value less than or equal to the number of void counters
/// on it." (CR 406.2, 101.4, 608.2h, 202.3): all at once, the counters read as the ability resolves, or as this artifact last
/// existed if it has left the battlefield (then it is not exiled itself).
fn annihilate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::Void).max(0) as u32;
    let caught = |g: &dyn Game, id: ObjectId| {
        let chars = g.chars(id);
        (chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)) && g.mana_value(id) <= counters
    };
    let mut exiled: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| caught(g, id)).collect();
    if targets::permanent(g, item.object) && !exiled.contains(&item.object) {
        exiled.push(item.object);
    }
    exiled.extend(graveyards::cards_in_graveyards(g.state()).filter(|&id| caught(g, id)));
    g.exile_all(&exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::Void as usize }>),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        annihilate,
        "At the beginning of your upkeep, exile this artifact, all creatures and planeswalkers with mana value less than or equal to the number of void counters on it, and all creature and planeswalker cards in graveyards with mana value less than or equal to the number of void counters on it.",
    )],
    ..oracle::SPHERE_OF_ANNIHILATION
};
