use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select, triggers, vote};
use cantrip_oracle as oracle;

/// "For each fellowship vote, the voter chooses a creature they control. You gain control of each creature chosen this way, and
/// they gain "This creature can't attack its owner." Then for each aid vote, put a +1/+1 counter on each creature you control."
/// The voters choose in turn order from the active player, then all of the creatures change control at once (the ruling), so
/// the counters go on them too. A creature chosen that does not change hands gains the restriction all the same.
fn secret_council(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let [fellowship, aid] = vote::secretly_for_options::<2>(g, item, &CARD)?;
    let mut chosen: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &fellowship, |g, voter| {
        let creatures: Vec<ObjectId> = g.permanents_of(voter).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        chosen.extend(choose::select(g, voter, item.object, Purpose::Choose, creatures, select::creature_cards(select::exactly(1)))?);
        Ok(())
    })?;
    instruction(g, |g| {
        g.gain_control_of_all(item.object, &chosen, you, Duration::Indefinite);
        for &creature in &chosen {
            let owner = g.obj(creature).owner;
            g.add_effect(item.object, creature, EffectKind::CantAttackPlayer { player: owner, planeswalkers: false }, Duration::Indefinite);
        }
    });
    g.end_sentence();
    effects::counters_on_creatures_you_control(g, you, CounterKind::PlusOne, aid.len() as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        secret_council,
        "Secret council — When Elrond enters, each player secretly votes for fellowship or aid, then those votes are revealed. For each fellowship vote, the voter chooses a creature they control. You gain control of each creature chosen this way, and they gain \"This creature can't attack its owner.\" Then for each aid vote, put a +1/+1 counter on each creature you control.",
    )],
    labels: &["fellowship", "aid"],
    ..oracle::ELROND_OF_THE_WHITE_COUNCIL
};
