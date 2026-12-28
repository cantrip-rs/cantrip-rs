use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this artifact is put into a graveyard from the battlefield, its owner shuffles it into their library." The trigger
/// names the battlefield object (CR 603.10a), which has become a new object in the graveyard (CR 400.7), so the card is found
/// there first and only that card moves (as Rancor's return does).
fn shuffle_what_it_became_into_its_owners_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.found_all_after_move(item.object);
    g.put_into_library(&cards, LibraryPlace::ShuffledIn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::scry_then_draw::<1>, "When this artifact enters, scry 1, then draw a card."),
        ability(cost("{2}, {T}").and(SACRIFICE_THIS), effects::gain_three_life,"{2}, {T}, Sacrifice this artifact: You gain 3 life."),
        triggered(triggers::THIS_DIES, shuffle_what_it_became_into_its_owners_library, "When this artifact is put into a graveyard from the battlefield, its owner shuffles it into their library."),
    ],
    ..oracle::LEMBAS
};
