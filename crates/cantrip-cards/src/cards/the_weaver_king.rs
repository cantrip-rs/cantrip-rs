use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{choose, effects, history, triggers};
use cantrip_oracle as oracle;

const CREATURE_CARD: Selection = select::creature_cards(select::exactly(1));

/// "They mill that many cards. Then for each opponent, put a creature card from that player's graveyard that was put there from their
/// library this turn onto the battlefield under your control" (CR 701.17a, 608.2c-d, 110.2a): one card is chosen for each opponent
/// who has one, whoever was dealt the damage and however the card left the library, and all of them enter together.
fn mill_then_put_a_milled_creature_from_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::that_player_mills_that_many(g, item)?;
    let mut chosen: Vec<(ObjectId, PlayerId)> = Vec::new();
    for opponent in g.state().opponents(item.controller) {
        let mut creatures = history::put_into_graveyard_from_library_this_turn(g, opponent);
        creatures.retain(|&card| g.chars(card).is(CardType::Creature));
        if let Some(&card) = choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, creatures, CREATURE_CARD)?.first() {
            chosen.push((card, item.controller));
        }
    }
    g.put_all_onto_battlefield(&chosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::deals_combat_damage_to_player_subject),
        mill_then_put_a_milled_creature_from_each_opponent,
        "Whenever The Weaver King deals combat damage to a player, they mill that many cards. Then for each opponent, put a creature card from that player's graveyard that was put there from their library this turn onto the battlefield under your control.",
    )],
    ..oracle::THE_WEAVER_KING
};
