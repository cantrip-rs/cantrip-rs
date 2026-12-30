use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "{T}: Add {W}. Put a time counter on this artifact." (CR 605.3a, 106.3, 122.1): the mana is added first, then the counter goes on, the
/// way the text reads. The color is fixed, so the chosen color is not read.
fn add_w_and_a_time_counter(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::W, 1);
    g.add_counters(asker.source, CounterKind::Time, 1);
    Ok(())
}

/// "Return each nonland permanent card with mana value X from your graveyard to the battlefield" (CR 400.3, 608.2b): X is the number of
/// time counters removed as the cost, read from the ability as it was put on the stack, and the cards are the ones in the
/// graveyard as it resolves. They return together.
fn return_each_nonland_permanent_card_with_mana_value_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = u32::from(item.x);
    let cards: Vec<(ObjectId, PlayerId)> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| targets::is_nonland_permanent_card(&g.chars(card)) && g.mana_value(card) == x)
        .map(|card| (card, you))
        .collect();
    if !cards.is_empty() {
        g.put_all_onto_battlefield(&cards)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_by(add_w_and_a_time_counter).colors(ColorSet::of(Color::White)), "{T}: Add {W}. Put a time counter on this artifact."),
        ability(
            TAP.and(remove_any_number_of_counters(CounterKind::Time)).and(EXILE_THIS),
            return_each_nonland_permanent_card_with_mana_value_x,
            "{T}, Remove X time counters from this artifact and exile it: Return each nonland permanent card with mana value X from your graveyard to the battlefield. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::HOURGLASS_OF_THE_LOST
};
