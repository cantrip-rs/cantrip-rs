use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{double, effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a number of 1/1 green Saproling creature tokens equal to the number of counters among creatures target player
/// controls" (CR 122.1, 608.2h): every counter of every kind on the creatures that player controls as the ability resolves.
fn saprolings_for_the_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let counters: u32 = g
        .permanents_of(player)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .map(|id| effects::counters_on(g, id))
        .sum();
    tokens::create(g, item.controller, &tokens::SAPROLING, counters)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            saprolings_for_the_counters,
            "When Ferrafor enters, create a number of 1/1 green Saproling creature tokens equal to the number of counters among creatures target player controls.",
        )
        .targets(&[targets::PLAYER]),
        ability(TAP, double::each_kind_of_counter_on_each_target, "{T}: Double the number of each kind of counter on target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::FERRAFOR_YOUNG_YEW
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
