use cantrip_api::*;
use cantrip_mechanics::{effects, history, mana};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each green creature that entered this turn." (CR 122.1, 608.2h, 400.7, 101.4): every green creature,
/// anyone's (the 2009-10-01 ruling), that entered this turn, its color and type as the ability resolves, all at once. "Green" is
/// read through the land's text (CR 612.2).
fn counters_on_green_creatures_that_entered(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let green = g.words(item.object).color(Color::Green);
    let entered: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.colors.has(green) && history::entered_this_turn(g.history(), id)
        })
        .collect();
    effects::counters_on_each(g, &entered, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        ability(TAP, counters_on_green_creatures_that_entered, "{T}: Put a +1/+1 counter on each green creature that entered this turn."),
    ],
    ..oracle::ORAN_RIEF_THE_VASTWOOD
};
