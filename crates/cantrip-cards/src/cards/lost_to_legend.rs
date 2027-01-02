use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Target nonland historic permanent" (CR 115.1, 700.6): a nonland permanent on the battlefield that is an artifact, legendary
/// or a Saga, whoever controls it.
fn nonland_historic_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id) && !q.chars(id).is(CardType::Land) && triggers::is_historic(q, id))
}

/// "Put target nonland historic permanent into its owner's library fourth from the top" (CR 401.7): `FromTop(3)`. A
/// library of three or fewer cards takes it at the bottom, which the engine does by itself (Lost to Legend's ruling).
fn fourth_from_the_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(id) = targets::object(g, item, 0) {
        g.put_into_library(&[id], LibraryPlace::FromTop(3));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(nonland_historic_permanent)], fourth_from_the_top), ..oracle::LOST_TO_LEGEND };
