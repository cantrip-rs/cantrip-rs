use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, put a +1/+1 counter on this creature, then sacrifice this creature unless you pay {1} for each
/// +1/+1 counter on it" (CR 503.1a, 118.12a). The count is read after the counter is put on.
fn upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    let n = g.obj(item.object).counters(CounterKind::PlusOne) as u32;
    effects::sacrifice_this_unless_pay(g, item, of_mana(generic(n)))
}

/// "When this creature leaves the battlefield, target opponent creates an X/X blue Orb creature token with flying, where X is the number
/// of +1/+1 counters on this creature." The counters are as it last was (CR 608.2h, 603.10a).
fn orb_for_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = item.target(0).player() else { return Ok(()) };
    let x = g.obj(item.object).counters(CounterKind::PlusOne);
    tokens::create_sized(g, item.object, opponent, &ORB, (x, x), 1)?;
    Ok(())
}

/// The X/X blue Orb creature token with flying (CR 111.1), 0/0 as defined; its size is given as it is made with `create_sized`.
static ORB: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Orb)
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            upkeep,
            "At the beginning of your upkeep, put a +1/+1 counter on this creature, then sacrifice this creature unless you pay {1} for each +1/+1 counter on it.",
        ),
        triggered(
            triggers::THIS_LEAVES,
            orb_for_opponent,
            "When this creature leaves the battlefield, target opponent creates an X/X blue Orb creature token with flying, where X is the number of +1/+1 counters on this creature.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::PHANTASMAL_SPHERE
};

pub static EXTRA: &[&CardDef] = &[&ORB];
