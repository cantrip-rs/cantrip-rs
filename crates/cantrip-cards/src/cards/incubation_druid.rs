use cantrip_api::*;
use cantrip_mechanics::{adapt, mana};
use cantrip_oracle as oracle;

/// "{T}: Add one mana of any type that a land you control could produce. If this creature has a +1/+1 counter on it, add
/// three mana of that type instead." (CR 605.1a, 106.7): one type is chosen among those a land its controller controls could
/// produce, and three of it are added in place of one while this creature has any +1/+1 counter as the ability resolves. With
/// no type to choose it adds nothing, counter or not (CR 106.5).
fn add_one_or_three(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let Some(mana) = mana::choose_a_type_a_land_you_control_could_produce(g, asker)? else { return Ok(()) };
    let amount = if g.obj(asker.source).counters(CounterKind::PlusOne) > 0 { 3 } else { 1 };
    g.add_mana(asker.controller, mana, amount);
    Ok(())
}

/// "{3}{G}{G}: Adapt 3." (CR 701.46a).
fn adapt_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    adapt::adapt(g, item.object, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP,
            add_by(add_one_or_three),
            "{T}: Add one mana of any type that a land you control could produce. If this creature has a +1/+1 counter on it, add three mana of that type instead.",
        ),
        ability(cost("{3}{G}{G}"), adapt_three, "{3}{G}{G}: Adapt 3."),
    ],
    ..oracle::INCUBATION_DRUID
};
