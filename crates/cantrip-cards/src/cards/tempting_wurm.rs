use cantrip_api::*;
use cantrip_mechanics::{hand, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Each opponent may put any number of artifact, creature, enchantment, and/or land cards from their hand onto the battlefield"
/// (CR 101.4): no land is played, and all the chosen cards enter at once.
fn each_opponent_may_put_any_number(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(item.controller).any(|o| o == p)).collect();
    hand::each_may_put_onto_battlefield(g, &opponents, item.object, select::artifact_creature_enchantment_or_land_cards(select::ANY_NUMBER))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        each_opponent_may_put_any_number,
        "When this creature enters, each opponent may put any number of artifact, creature, enchantment, and/or land cards from their hand onto the battlefield.",
    )],
    ..oracle::TEMPTING_WURM
};
