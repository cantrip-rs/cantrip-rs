use cantrip_api::*;
use cantrip_mechanics::{triggers, vote};
use cantrip_oracle as oracle;

/// "If carnage gets more votes, sacrifice this artifact and destroy all nonland permanents. If homage gets more votes or the
/// vote is tied, draw a card." The permanents are destroyed even if this artifact can't be sacrificed.
fn carnage_or_homage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if vote::first_option_wins(g, item, &CARD)? {
        g.sacrifice(item.controller, &[item.object]);
        let nonland: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
        g.destroy_all(&nonland);
    } else {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        carnage_or_homage,
        "Will of the council — At the beginning of your upkeep, starting with you, each player votes for carnage or homage. If carnage gets more votes, sacrifice this artifact and destroy all nonland permanents. If homage gets more votes or the vote is tied, draw a card.",
    )],
    labels: &["carnage", "homage"],
    ..oracle::COERCIVE_PORTAL
};
