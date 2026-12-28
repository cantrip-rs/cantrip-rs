use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::select::{self, Part, Selection};
use cantrip_mechanics::{choose, effects};
use cantrip_oracle as oracle;

/// "A land card or Elf card" (CR 205.2a, 205.3, 612.2): "Elf" is read through this card's words; a noncreature Elf card counts.
fn land_or_elf(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let elf = q.words(choice.source).subtype(Subtype::Elf);
    Verdict::each(choice, |card| q.chars(card).is(CardType::Land) || q.chars(card).has_subtype(elf))
}

const LAND_OR_ELF: Part = part(&(land_or_elf as SelectFn), 0, "");

/// "Mill three cards, then return a land card or Elf card from your graveyard to your hand. If you can't, draw a card."
/// (CR 701.17a, 608.2c, 608.2d): no target; the card is chosen from the whole graveyard after the mill, and one must be
/// returned if there is one (the rulings).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.mill(you, 3);
    g.end_sentence();
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let rule = Selection::of(select::as_many_as_can(1), &[LAND_OR_ELF]).called("land or Elf");
    let chosen = choose::select(g, you, item.object, Purpose::PutIntoHand, graveyard, rule)?;
    g.return_to_hand(&chosen);
    g.end_sentence();
    if chosen.is_empty() {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ROOTS_OF_WISDOM };
