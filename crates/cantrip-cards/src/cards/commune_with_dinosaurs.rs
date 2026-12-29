use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::library::{look_at_top_select, Rest};
use cantrip_mechanics::select::{self, Part};
use cantrip_oracle as oracle;

/// "A Dinosaur or land card" (CR 205.3, 612.2): a card that is a land, or has the creature type, read through the words of this
/// spell's text.
fn dinosaur_or_land(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let dinosaur = lands::word(q, choice.source, lands::sub(Subtype::Dinosaur));
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        chars.is(CardType::Land) || chars.has_subtype(dinosaur)
    })
}

const DINOSAUR_OR_LAND: Part = select::part(&(dinosaur_or_land as SelectFn), 0, "");

/// "Look at the top five cards of your library. You may reveal a Dinosaur or land card from among them and put it into your hand.
/// Put the rest on the bottom of your library in any order." (CR 401.4, 701.20a)
fn commune(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(DINOSAUR_OR_LAND).called("Dinosaur or land");
    look_at_top_select(g, item.controller, item.object, 5, rule, true, Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], commune), ..oracle::COMMUNE_WITH_DINOSAURS };
