use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select};
use cantrip_oracle as oracle;

/// Discovery: "Surveil 2, then draw a card."
pub static DISCOVERY: CardDef = CardDef { spell: spell(&[], effects::surveil_2_then_draw_a_card), ..oracle::DISCOVERY };

/// The nonland permanents `player` controls whose mana value is the greatest among all the permanents they control, lands
/// included, as the text says: a land that ties or beats the rest is counted but not returned.
fn greatest_nonland_permanents(q: &dyn Query, player: PlayerId) -> Vec<ObjectId> {
    let permanents = q.permanents_of(player);
    let greatest = permanents.iter().map(|&id| q.mana_value(id)).max().unwrap_or(0);
    permanents.into_iter().filter(|&id| q.mana_value(id) == greatest && !q.chars(id).is(CardType::Land)).collect()
}

/// "Each opponent returns a nonland permanent they control with the greatest mana value among permanents they control to its
/// owner's hand, then discards a card." In turn order each opponent chooses, knowing the choices before theirs; the chosen
/// permanents return at once; then each opponent discards, one with no permanent to return too (CR 101.4, the rulings).
fn dispersal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let mut returned = Vec::new();
    players::each_in_turn(g, &opponents, |g, player| {
        let tied = greatest_nonland_permanents(g, player);
        returned.extend(choose::select(g, player, item.object, Purpose::ReturnToHand, tied, select::cards(select::exactly(1)))?);
        Ok(())
    })?;
    g.return_to_hand(&returned);
    effects::each_opponent_discards_a_card(g, item)
}

pub static DISPERSAL: CardDef = CardDef { spell: spell(&[], dispersal), ..oracle::DISPERSAL };

pub static CARD: CardDef = CardDef { split: Some((&DISCOVERY, &DISPERSAL)), ..oracle::DISCOVERY_DISPERSAL };

pub static EXTRA: &[&CardDef] = &[&DISCOVERY, &DISPERSAL];
