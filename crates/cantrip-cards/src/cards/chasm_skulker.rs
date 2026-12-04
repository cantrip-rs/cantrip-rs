use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_DIES, YOU_DRAW_A_CARD};
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "When this creature dies, create X 1/1 blue Squid creature tokens with islandwalk, where X is the number of +1/+1
/// counters on this creature" (CR 603.10a, 608.2h, 111.1): X is the count of +1/+1 counters it had as it last existed on
/// the battlefield, which stays on its object after it died - the +1/+1 counters it had when -1/-1 counters killed it, since the
/// state-based action that removes the pairs (CR 704.5q) happens with the one that puts it into the graveyard (CR 704.3; its
/// ruling 2014-07-18). The tokens are made together, as one event.
fn create_squids_for_its_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).counters(CounterKind::PlusOne) as u32;
    tokens::create(g, item.controller, &tokens::SQUID_ISLANDWALK, x)?;
    Ok(())
}

/// "Whenever you draw a card, put a +1/+1 counter on this creature" triggers once for each card drawn (CR 121.2, its ruling
/// 2014-07-18).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(YOU_DRAW_A_CARD, effects::plus_one_counter_on_this, "Whenever you draw a card, put a +1/+1 counter on this creature."),
        triggered(
            THIS_DIES,
            create_squids_for_its_counters,
            "When this creature dies, create X 1/1 blue Squid creature tokens with islandwalk, where X is the number of +1/+1 counters on this creature.",
        ),
    ],
    ..oracle::CHASM_SKULKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUID_ISLANDWALK];
