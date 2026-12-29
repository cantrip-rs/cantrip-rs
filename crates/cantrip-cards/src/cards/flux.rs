use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players};
use cantrip_oracle as oracle;

/// "Each player discards any number of cards, then draws that many cards. Draw a card." (CR 101.4, 701.9, 121.2c): each player in turn
/// order from the active player chooses, the cards chosen are discarded together, and then each player in the same order draws as many
/// as they discarded, so no one chooses knowing what another drew. The caster's one card comes last.
fn each_player_discards_then_draws_then_caster_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        let hand = g.state().zone(Zone::hand(player)).to_vec();
        chosen.extend(choose::any_number_of(g, player, item.object, Purpose::Discard, "", hand.clone(), hand)?);
        Ok(())
    })?;
    // A card discarded is a new object (CR 400.7), still its owner's: the player who discarded it.
    let discarders: Vec<PlayerId> = g.discard_together(&chosen).into_iter().map(|card| g.obj(card).owner).collect();
    for player in order {
        g.draw(player, count_u32(discarders.iter().filter(|&&p| p == player).count()));
    }
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], each_player_discards_then_draws_then_caster_draws),
    ..oracle::FLUX
};
