use cantrip_api::*;
use cantrip_mechanics::{choose, effects, protection, select, triggers};
use cantrip_oracle as oracle;

const PUT_ONE_ON_THE_BOTTOM: Question = Question::new(
    "Bottom", "put a card from your graveyard on the bottom of your library?", "If you don't, sacrifice this creature", "Put one", "Don't",
);

/// "At the beginning of your upkeep, sacrifice this creature unless you put a card from your graveyard on the bottom of your
/// library." (CR 608.2, 701.21a, 401.4): asked only if the graveyard holds a card (an empty one can't be put from, so the
/// creature is sacrificed); the card is chosen as the trigger resolves, and the choice is the one that spares the creature.
fn sacrifice_creature_unless_bottom_a_graveyard_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let graveyard = g.graveyard_of(item.controller);
    let mut paid = false;
    if !graveyard.is_empty() && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&PUT_ONE_ON_THE_BOTTOM))? {
        let chosen = choose::select(g, item.controller, item.object, Purpose::PutOnBottom, graveyard, select::cards(select::exactly(1)))?;
        if let Some(&card) = chosen.first() {
            g.put_into_library(&[card], LibraryPlace::Bottom);
            paid = true;
        }
    }
    if !paid {
        g.sacrifice(item.controller, &[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::Black as u8 }>("Protection from black")],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        sacrifice_creature_unless_bottom_a_graveyard_card,
        "At the beginning of your upkeep, sacrifice this creature unless you put a card from your graveyard on the bottom of your library.",
    )],
    ..oracle::ANURID_SCAVENGER
};
