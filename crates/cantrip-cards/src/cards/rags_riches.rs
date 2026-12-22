use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select};
use cantrip_oracle as oracle;

/// "All creatures get -2/-2 until end of turn." (CR 611.2c): the creatures on the battlefield as it resolves.
fn rags(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_all_creatures(g, item.object, -2, -2);
    Ok(())
}

pub static RAGS: CardDef = CardDef {
    spell: spell(&[], rags),
    ..oracle::RAGS
};

/// "Each opponent chooses a creature they control. You gain control of those creatures." (CR 101.4, 608.2c): in turn order, each
/// opponent chooses one of their creatures, in view of the board, and a player with one creature has no choice; you gain control
/// of every creature chosen.
fn riches(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &opponents, |g, who| {
        let creatures: Vec<ObjectId> = g.permanents_of(who).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        if creatures.len() <= 1 {
            chosen.extend(creatures);
        } else if let Some(pick) = choose::select(g, who, item.object, Purpose::Choose, creatures, select::creature_cards(select::exactly(1)))?.first() {
            chosen.push(*pick);
        }
        Ok(())
    })?;
    g.gain_control_of_all(item.object, &chosen, item.controller, Duration::Indefinite);
    Ok(())
}

/// Aftermath (CR 702.127): cast only from a graveyard, then exiled.
pub static RICHES: CardDef = CardDef {
    spell: spell(&[], riches),
    ..oracle::RICHES
};

pub static CARD: CardDef = CardDef {
    split: Some((&RAGS, &RICHES)),
    ..oracle::RAGS_RICHES
};

pub static EXTRA: &[&CardDef] = &[&RAGS, &RICHES];
