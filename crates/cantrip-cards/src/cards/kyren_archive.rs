use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

const EXILE_TOP_CARD: Question =
    Question::new("ExileTopCardFaceDown", "exile the top card of your library face down?", "Chosen as the ability resolves", "Exile it", "Don't");

fn may_exile_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&EXILE_TOP_CARD))? {
        library::exile_top_card_face_down_unseen(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, may_exile_top_card, "At the beginning of your upkeep, you may exile the top card of your library face down."),
        ability(
            cost("{5}").and(DISCARD_HAND).and(SACRIFICE_THIS),
            effects::return_exiled_to_hand,
            "{5}, Discard your hand, Sacrifice this artifact: Put all cards exiled with this artifact into their owner's hand.",
        ),
    ],
    ..oracle::KYREN_ARCHIVE
};
