use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create a 2/2 black Zombie creature token, then put a +1/+1 counter on each Zombie creature you control" (CR 111.1, 122.1): the
/// token is made first, so it gets a counter too. A Zombie that is no creature gets none.
fn create_a_zombie_then_counter_each_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ZOMBIE, 1)?;
    effects::counters_on_each_creature_of_subtype_you_control(g, item, Subtype::Zombie, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "{2}{U}, {T}, Exile a creature card from your graveyard" (CR 602.2b): the exiled card is part of the cost.
    abilities: &[ability(
        cost("{2}{U}, {T}").and(exile_from_graveyard_of(1, filters::creature)),
        create_a_zombie_then_counter_each_zombie,
        "{2}{U}, {T}, Exile a creature card from your graveyard: Create a 2/2 black Zombie creature token, then put a +1/+1 counter on each Zombie creature you control.",
    )],
    ..oracle::HAVENGUL_RUNEBINDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
