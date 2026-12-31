use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select};
use cantrip_oracle as oracle;

/// "Exile Ill-Gotten Gains. Each player discards their hand, then returns up to three cards from their graveyard to their
/// hand." (CR 608.2c, 101.4): the spell leaves first, so it is in no graveyard to return from; every hand is discarded at
/// once; then each player chooses in turn order, not targeting and knowing the choices before theirs (CR 101.4b), and the
/// chosen cards return together.
fn gains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.exile(item.object);
    g.end_sentence();
    effects::each_player_discards_their_hand(g, item)?;
    g.end_sentence();
    let mut taken = Vec::new();
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    players::each_in_turn(g, &everyone, |g, player| {
        let mut graveyard: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
        graveyard.reverse();
        taken.extend(choose::select(g, player, item.object, Purpose::PutIntoHand, graveyard, select::cards(select::up_to(3)))?);
        Ok(())
    })?;
    g.return_to_hand(&taken);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], gains), ..oracle::ILL_GOTTEN_GAINS };
