use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Bonfire of the Damned deals X damage to target player or planeswalker and each creature that player or that planeswalker's
/// controller controls." (CR 120.3, 608.2b, 107.3m): X is the X it was cast with, read from the spell, and the damage is dealt
/// together to the target and to each creature its controller controls, all as one event. A targeted planeswalker that is also a
/// creature is named by both halves and dealt X twice, as Chandra's Fury would deal it 4 and 1 (no ruling says). A spell whose only
/// target is illegal does not resolve at all (CR 608.2b).
fn deal_x_to_target_and_each_creature_it_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(g.obj(item.object).x);
    let target = g.state().target(item, 0);
    let controller = match target {
        Target::Player(player) => player,
        Target::Object(planeswalker) => g.controller(planeswalker),
        _ => return Ok(()),
    };
    let mut hits = vec![(item.object, target, x)];
    hits.extend(
        g.state()
            .battlefield()
            .iter()
            .copied()
            .filter(|&id| g.chars(id).is(CardType::Creature) && g.controller(id) == controller)
            .map(|id| (item.object, Target::Object(id), x)),
    );
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER_OR_PLANESWALKER], deal_x_to_target_and_each_creature_it_controls),
    miracle: Some(mana("{X}{R}")),
    ..oracle::BONFIRE_OF_THE_DAMNED
};
