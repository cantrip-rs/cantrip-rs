use cantrip_api::*;
use cantrip_mechanics::{choose, delirium, sacrifice_chosen, select, targets};
use cantrip_oracle as oracle;

/// "Target player sacrifices a creature or planeswalker of their choice", or with delirium "a creature and a planeswalker of their
/// choice" instead (CR 701.21a, 614.1a), judged as the spell resolves.
fn target_player_sacrifices(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    if delirium(g, item.controller) {
        a_creature_and_a_planeswalker(g, player, item.object)
    } else {
        sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)).map(drop)
    }
}

/// "Sacrifices a creature and a planeswalker": both are chosen, then sacrificed together. A permanent of both types is only one of the
/// two, so the player has to give two permanents whenever two can be one each (the ruling): a creature is offered only if that leaves
/// a planeswalker to give with it, unless none does.
fn a_creature_and_a_planeswalker(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<(), Suspend> {
    let of = |g: &dyn Game, kind: CardType| -> Vec<ObjectId> {
        g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(kind) && g.can_sacrifice(player, id)).collect()
    };
    let (creatures, mut walkers) = (of(&*g, CardType::Creature), of(&*g, CardType::Planeswalker));
    let paired: Vec<ObjectId> = creatures.iter().copied().filter(|&creature| walkers.iter().any(|&walker| walker != creature)).collect();
    let mut doomed = one_of(g, player, source, if paired.is_empty() { creatures } else { paired }, "creature")?;
    walkers.retain(|walker| !doomed.contains(walker));
    doomed.extend(one_of(g, player, source, walkers, "planeswalker")?);
    g.sacrifice(player, &doomed);
    Ok(())
}

/// One of `eligible` of the player's choice, none if there is none.
fn one_of(g: &mut dyn Game, player: PlayerId, source: ObjectId, eligible: Vec<ObjectId>, word: &'static str) -> Result<Vec<ObjectId>, Suspend> {
    choose::select(g, player, source, Purpose::Sacrifice, eligible, select::cards(select::exactly(1)).called(word))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_sacrifices),
    ..oracle::TO_THE_SLAUGHTER
};
