use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, vote};
use cantrip_oracle as oracle;

/// "If grace gets more votes, each player returns each creature card from their graveyard to the battlefield. If condemnation
/// gets more votes or the vote is tied, destroy all creatures other than this creature." The cards return together, each under
/// the control of the player whose graveyard it was in (CR 101.4).
fn grace_or_condemnation(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if vote::first_option_wins(g, item, &CARD)? {
        let mut returning: Vec<(ObjectId, PlayerId, bool, PlayerId)> = Vec::new();
        for player in g.state().apnap() {
            let graveyard = g.state().zone(Zone::graveyard(player));
            returning.extend(graveyard.iter().filter(|&&card| g.chars(card).is(CardType::Creature)).map(|&card| (card, player, false, player)));
        }
        g.put_all_onto_battlefield_by(&returning, &[])?;
    } else {
        let others: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| id != item.object).collect();
        g.destroy_all(&others);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        grace_or_condemnation,
        "Will of the council — When this creature enters, starting with you, each player votes for grace or condemnation. If grace gets more votes, each player returns each creature card from their graveyard to the battlefield. If condemnation gets more votes or the vote is tied, destroy all creatures other than this creature.",
    )],
    labels: &["grace", "condemnation"],
    ..oracle::MAGISTER_OF_WORTH
};
