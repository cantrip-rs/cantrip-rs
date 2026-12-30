use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, mill three cards, then return any number of artifact creature cards with total mana value 6 or
/// less from your graveyard to the battlefield." (CR 603.6a, 701.17a, 608.2c, 202.3): the milling is done first, so the cards it
/// put into the graveyard can be chosen; the choice is made as the ability resolves and the total is the cards chosen together.
fn mill_three_then_return_artifact_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.mill(you, 3);
    g.end_sentence();
    let graveyard = g.state().graveyard_cards(you).collect();
    let rule = Selection::new(select::ANY_NUMBER)
        .with(select::CREATURE)
        .with(select::ARTIFACT)
        .with(select::total_mana_value_at_most(6))
        .called("artifact creature");
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, graveyard, rule)?;
    let cards: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        mill_three_then_return_artifact_creatures,
        "When this creature enters, mill three cards, then return any number of artifact creature cards with total mana value 6 or less from your graveyard to the battlefield.",
    )],
    ..oracle::TECHNOMANCER
};
