use cantrip_api::*;
use cantrip_mechanics::{chosen_to_sacrifice, effects, players, the_ring, triggers};
use cantrip_oracle as oracle;

/// "Each opponent sacrifices a creature of their choice that dealt combat damage to you this turn. The Ring tempts you." Each opponent
/// in turn order chooses among the creatures they control as this resolves that dealt combat damage to the ability's controller at
/// any time this turn, one that has changed zones since being another object (CR 400.7), and all chosen are sacrificed at once (CR
/// 101.4, 701.21a). The Ring tempts you whether or not anything was sacrificed (CR 701.54a).
fn each_opponent_sacrifices_a_creature_that_damaged_you_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let damaged_you: Vec<ObjectId> =
        g.history().damage_dealt().filter(|d| d.combat && d.amount > 0 && d.target == Target::Player(you)).map(|d| d.source).collect();
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(you).any(|o| o == p)).collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &opponents, |g, who| {
        let eligible = g.permanents_of(who).into_iter().filter(|&id| damaged_you.contains(&id) && g.chars(id).is(CardType::Creature)).collect();
        chosen.extend(chosen_to_sacrifice(g, who, item.object, 1, eligible)?.into_iter().map(|id| (who, id)));
        Ok(())
    })?;
    g.sacrifice_each(&chosen);
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_DEALS_COMBAT_DAMAGE_TO_YOU,
            each_opponent_sacrifices_a_creature_that_damaged_you_then_the_ring_tempts_you,
            "Whenever one or more creatures deal combat damage to you, each opponent sacrifices a creature of their choice that dealt combat damage to you this turn. The Ring tempts you.",
        )
        .once_per_batch(),
        ability(
            discard_cards(1),
            effects::this_gains_indestructible_then_tap,
            "Discard a card: Witch-king of Angmar gains indestructible until end of turn. Tap him.",
        ),
    ],
    ..oracle::WITCH_KING_OF_ANGMAR
};
