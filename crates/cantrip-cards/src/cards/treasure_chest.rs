use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, tokens};
use cantrip_oracle as oracle;

const ARTIFACT_ASK: Question = Question::new(
    "SearchLibrary",
    "put the card you found onto the battlefield?",
    "Only an artifact card is put there. Declining, or having found any other card, puts it into your hand",
    "Put it onto the battlefield",
    "Put it into your hand",
);

/// "Search your library for a card. If it's an artifact card, you may put it onto the battlefield. Otherwise, put that card into
/// your hand. Then shuffle" (CR 701.23): "otherwise" is whenever the card is not put onto the battlefield, an artifact card the player
/// keeps back or one that can't enter included. The card put into the hand is not revealed, so the player is asked whatever it is: asking only
/// of an artifact card would tell the others it is one (CR 400.2).
fn search_for_a_card_artifact_or_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let found = library::search(g, player, player, item.object, SearchDestination::Hand, select::CARD)?;
    if let Some(&card) = found.first() {
        if effects::ask_may(g, player, item.object, Purpose::Ask(&ARTIFACT_ASK))? && g.chars(card).is(CardType::Artifact) {
            g.put_onto_battlefield_by(card, player, false, player)?;
        }
        // Still the card found, so it was not put onto the battlefield: declined, no artifact, or unable to enter (Grafdigger's Cage).
        if g.obj(card).became.is_none() {
            library::put_found_into_hand(g, player, &[card], false);
        }
    }
    g.shuffle(player);
    Ok(())
}

/// "Roll a d20. 1 | Trapped! — You lose 3 life. 2—9 | Create five Treasure tokens. 10—19 | You gain 3 life and draw three cards. 20 |" the library
/// search above (CR 706.3).
fn roll_for_treasure_chest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1 => {
            g.lose_life(item.controller, 3);
            Ok(())
        }
        2..=9 => {
            tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 5, false)?;
            Ok(())
        }
        10..=19 => {
            effects::gain_life(g, item, 3)?;
            effects::draw(g, item, 3)
        }
        20 => search_for_a_card_artifact_or_hand(g, item),
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}").and(SACRIFICE_THIS),
        roll_for_treasure_chest,
        "{4}, Sacrifice this artifact: Roll a d20. 1 | Trapped! \u{2014} You lose 3 life. 2\u{2014}9 | Create five Treasure tokens. 10\u{2014}19 | You gain 3 life and draw three cards. 20 | Search your library for a card. If it's an artifact card, you may put it onto the battlefield. Otherwise, put that card into your hand. Then shuffle.",
    )],
    ..oracle::TREASURE_CHEST
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
