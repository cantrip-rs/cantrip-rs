use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards};
use cantrip_oracle as oracle;

/// "They're black Zombies in addition to their other colors and types" (CR 105.3, 205.1b, 611.2e): what each enters as, both words
/// read through the text (CR 612.2), for as long as it stays the object it is.
static AS_A_BLACK_ZOMBIE_TOO: EntersAs = EntersAs { subtypes: &[Subtype::Zombie], adds_colors: ColorSet::of(Color::Black), ..EntersAs::NONE };

/// "Put all creature cards from all graveyards onto the battlefield under your control." (CR 404.1, 110.2a, 101.4): all at once.
fn raise_the_dead(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> = graveyards::creature_cards_in_graveyards(g).map(|card| (card, you)).collect();
    g.put_all_onto_battlefield_becoming(&cards, item, &AS_A_BLACK_ZOMBIE_TOO, &[])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(TAP).and(discard_cards(1)),
            effects::counters_on_self::<{ CounterKind::Study as usize }, 1>,
            "{1}, {T}, Discard a card: Put a study counter on Grimoire of the Dead.",
        ),
        ability(
            TAP.and(remove_counters(CounterKind::Study, 3)).and(SACRIFICE_THIS),
            raise_the_dead,
            "{T}, Remove three study counters from Grimoire of the Dead and sacrifice it: Put all creature cards from all graveyards onto the battlefield under your control. They're black Zombies in addition to their other colors and types.",
        ),
    ],
    ..oracle::GRIMOIRE_OF_THE_DEAD
};
