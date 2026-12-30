use cantrip_api::*;
use cantrip_mechanics::{choose, foretell, select, targets, triggers};
use cantrip_oracle as oracle;

/// "You may exile any number of non-Angel creatures you control until this creature leaves the battlefield" (CR 610.3): chosen as the
/// ability resolves and exiled together; they return under their owners' control the moment it leaves. Nothing is exiled if it has
/// already left (CR 610.3b), so nothing is asked then. The word Angel is read through this card's text (CR 612.2).
fn exile_until_it_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !targets::permanent(g, item.object) {
        return Ok(());
    }
    let angel = g.words(item.object).subtype(Subtype::Angel);
    let mut creatures = g.permanents_of(item.controller);
    creatures.retain(|&id| {
        let chars = g.chars(id);
        chars.is(CardType::Creature) && !chars.has_subtype(angel)
    });
    let rule = select::cards(select::ANY_NUMBER).called("non-Angel creature");
    let chosen = choose::select(g, item.controller, item.object, Purpose::Exile, creatures, rule)?;
    g.exile_with(&chosen, g.linked(item), true);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_until_it_leaves,
            "When this creature enters, you may exile any number of non-Angel creatures you control until this creature leaves the battlefield.",
        ),
        foretell::ABILITY,
    ],
    foretell: Some(mana("{2}{W}")),
    ..oracle::GLORIOUS_PROTECTOR
};
