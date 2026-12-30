use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{choose, targets, top_of_library};
use cantrip_oracle as oracle;

/// "Land and/or legendary permanent cards" (CR 110.4, 205.4d): a land card, or a permanent card that is legendary. A legendary
/// instant or sorcery is not a permanent card.
fn land_or_legendary_permanent(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        chars.is(CardType::Land) || (chars.supertypes.legendary && targets::is_permanent_card(&chars))
    })
}

const LAND_OR_LEGENDARY_PERMANENT: select::Part = select::part(&(land_or_legendary_permanent as SelectFn), 0, "");

/// "Look at the top X cards of your library. You may put any number of land and/or legendary permanent cards with mana value X
/// or less from among them onto the battlefield. Put the rest into your graveyard." (CR 107.3, 202.3e, 603.6a, 608.2c): X is the
/// number chosen as it was cast, the cards chosen enter together, and the others are then put into the graveyard. "You may cast a
/// legendary sorcery only if ..." is the core's (CR 205.4e).
fn vow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, item.x as usize);
    if looked.is_empty() {
        return Ok(());
    }
    g.look_at(you, &looked);
    let rule = Selection::new(select::ANY_NUMBER)
        .with(LAND_OR_LEGENDARY_PERMANENT)
        .with(select::mana_value_at_most(item.x))
        .called("land or legendary permanent");
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, looked.clone(), rule)?;
    let entering: Vec<_> = chosen.into_iter().map(|card| (card, you, false, you)).collect();
    g.put_all_onto_battlefield_by(&entering, &[])?;
    g.end_sentence();
    // What entered is no longer the object looked at (CR 400.7), so it is not moved; a chosen card that could not enter is.
    g.put_into_graveyard(&looked);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], vow), ..oracle::KAMAHLS_DRUIDIC_VOW };
