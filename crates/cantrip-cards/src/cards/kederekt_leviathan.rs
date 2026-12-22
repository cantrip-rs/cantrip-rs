use cantrip_api::*;
use cantrip_mechanics::{triggers, unearth};
use cantrip_oracle as oracle;

/// "When this creature enters, return all other nonland permanents to their owners' hands.": the nonland permanents
/// on the battlefield other than this creature, as the ability resolves, all together (CR 608.2f) and each to its owner's hand
/// (CR 400.3), a token among them ceasing to exist (CR 111.7). Lands stay. Unearth returns this creature to the battlefield,
/// so it enters and the ability triggers again (CR 603.6a).
fn return_all_other_nonland_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| id != item.object && !g.chars(id).is(CardType::Land)).collect();
    g.return_to_hand(&others);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            return_all_other_nonland_permanents,
            "When this creature enters, return all other nonland permanents to their owners' hands.",
        ),
        unearth::ability(mana("{6}{U}"), "Unearth {6}{U}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::KEDEREKT_LEVIATHAN
};
