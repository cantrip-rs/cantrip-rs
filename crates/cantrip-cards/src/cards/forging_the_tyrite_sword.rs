use cantrip_api::*;
use cantrip_mechanics::{library, select, tokens};
use cantrip_oracle as oracle;

/// "A card named Halvar, God of Battle or an Equipment card" (CR 201.2a): each card chosen has that name or is an Equipment.
fn equipment_or_named_halvar(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        q.chars(card).has_subtype(Subtype::Equipment) || library::object_names(q, card).contains(&"Halvar, God of Battle")
    })
}

/// III: "Search your library for a card named Halvar, God of Battle or an Equipment card, reveal it, put it into your hand, then
/// shuffle" (CR 701.23, 701.20, 701.24): a card with a stated quality, so the player may find none (CR 701.23b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(select::part(
        &(equipment_or_named_halvar as SelectFn),
        0,
        "named Halvar, God of Battle or Equipment",
    ));
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, tokens::create_a_treasure, "I \u{2014} Create a Treasure token."),
        chapter(2, tokens::create_a_treasure, "II \u{2014} Create a Treasure token."),
        chapter(3, search, "III \u{2014} Search your library for a card named Halvar, God of Battle or an Equipment card, reveal it, put it into your hand, then shuffle."),
    ],
    ..oracle::FORGING_THE_TYRITE_SWORD
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
