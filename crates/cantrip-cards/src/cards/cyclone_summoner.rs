use cantrip_api::*;
use cantrip_mechanics::{history, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Return all permanents to their owners' hands except for Giants, Wizards, and lands" (CR 205.3m, 612.2): together, whoever
/// controls them, the two creature types read through this card's text. A permanent of either type, creature or not, stays.
fn return_the_rest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let (giant, wizard) = (words.subtype(Subtype::Giant), words.subtype(Subtype::Wizard));
    let returned: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            !chars.has_subtype(giant) && !chars.has_subtype(wizard) && !chars.is(CardType::Land)
        })
        .collect();
    g.return_to_hand(&returned);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        return_the_rest,
        "When this creature enters, if you cast it from your hand, return all permanents to their owners' hands except for Giants, Wizards, and lands.",
    )
    .condition(history::if_you_cast_it_from_your_hand)],
    ..oracle::CYCLONE_SUMMONER
};
