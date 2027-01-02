use cantrip_api::*;
use cantrip_mechanics::{choose, each_of_players_sacrifices, players, select};
use cantrip_oracle as oracle;

/// "For each player, choose friend or foe. Each friend returns a creature card from their graveyard to their hand. Each foe
/// sacrifices a creature of their choice." (CR 608.2d, 101.4): you choose your friends as the spell resolves, yourself
/// included if you like, every other player being a foe. The friends choose in turn order and their cards return together,
/// then the foes choose in turn order and sacrifice together (the rulings).
fn maneuver(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let everyone: Vec<Target> = g.state().apnap().map(Target::Player).collect();
    let friends = choose::any_number_of_targets(g, item.controller, item.object, everyone, "Choose your friends; every other player is a foe")?;
    let turn_order: Vec<PlayerId> = g.state().apnap().collect();
    let (friends, foes): (Vec<PlayerId>, Vec<PlayerId>) = turn_order.into_iter().partition(|&p| friends.contains(&Target::Player(p)));
    let mut returning = Vec::new();
    players::each_in_turn(g, &friends, |g, friend| {
        let graveyard: Vec<ObjectId> = g.graveyard_of(friend).to_vec();
        let one = select::creature_cards(select::as_many_as_can(1));
        returning.extend(choose::select(g, friend, item.object, Purpose::PutIntoHand, graveyard, one)?);
        Ok(())
    })?;
    g.return_to_hand(&returning);
    g.end_sentence();
    each_of_players_sacrifices(g, &foes, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], maneuver), ..oracle::VIRTUSS_MANEUVER };
