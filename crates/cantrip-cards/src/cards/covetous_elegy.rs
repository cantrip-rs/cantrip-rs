use cantrip_api::*;
use cantrip_mechanics::{choose, players, select, tokens};
use cantrip_oracle as oracle;

/// "Each player chooses up to two creatures they control, then sacrifices the rest. Then you create a tapped Treasure token for each
/// creature your opponents control." (CR 101.4, 701.21a, 608.2c): the choices are made in turn order, then everything is sacrificed
/// together, and the creatures left are counted after that.
fn elegy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    let mut rest: Vec<(PlayerId, ObjectId)> = Vec::new();
    players::each_in_turn(g, &everyone, |g, player| {
        let creatures = creatures_of(g, player);
        let kept = choose::select(g, player, item.object, Purpose::Keep, creatures.clone(), select::Selection::of(select::up_to(2), &[]).called("creature"))?;
        rest.extend(creatures.into_iter().filter(|creature| !kept.contains(creature)).map(|creature| (player, creature)));
        Ok(())
    })?;
    g.sacrifice_each(&rest);
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let left: usize = opponents.into_iter().map(|opponent| creatures_of(g, opponent).len()).sum();
    tokens::create_tapped(g, item.controller, &tokens::TREASURE, left as u32)?;
    Ok(())
}

fn creatures_of(g: &dyn Game, player: PlayerId) -> Vec<ObjectId> {
    g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect()
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], elegy),
    ..oracle::COVETOUS_ELEGY
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
