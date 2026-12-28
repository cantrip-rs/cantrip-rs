use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 2/2 black Zombie creature token with decayed for each corpse counter on this artifact." (CR 608.2h): the Crypt was
/// sacrificed to pay the cost, so its counters are read as it last existed on the battlefield; all the tokens enter together.
fn a_zombie_for_each_corpse_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g.obj(item.object).counters(CounterKind::Corpse);
    tokens::create(g, item.controller, &tokens::ZOMBIE_DECAYED, n.max(0) as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        triggered(
            triggers::CREATURE_YOU_CONTROL_DIES,
            effects::counters_on_self::<{ CounterKind::Corpse as usize }, 1>,
            "Whenever a creature you control dies, put a corpse counter on this artifact.",
        ),
        ability(
            cost("{4}{B}{B}, {T}").and(SACRIFICE_THIS),
            a_zombie_for_each_corpse_counter,
            "{4}{B}{B}, {T}, Sacrifice this artifact: Create a 2/2 black Zombie creature token with decayed for each corpse counter on this artifact.",
        ),
    ],
    ..oracle::CROWDED_CRYPT
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_DECAYED];
