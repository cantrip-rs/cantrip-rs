use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, create an X/X black Horror creature token, where X is this creature's power." Its power is as it last was
/// on the battlefield, counters and effects included (CR 608.2h, 603.10a). The token is made with `create_sized` (CR 707.2).
fn horror_of_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = targets::power_or_last_known(g, item.object);
    tokens::create_sized(g, item.object, item.controller, &HORROR, (x, x), 1)?;
    Ok(())
}

/// The X/X black Horror creature token (CR 111.1), 0/0 as defined.
static HORROR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Horror)
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{B}").and(sacrifice(1, targets::filters::another_creature)),
            effects::two_plus_one_counters_on_this,
            "{1}{B}, Sacrifice another creature: Put two +1/+1 counters on this creature.",
        ),
        triggered(
            triggers::THIS_DIES,
            horror_of_its_power,
            "When this creature dies, create an X/X black Horror creature token, where X is this creature's power.",
        ),
    ],
    ..oracle::FLESH_CARVER
};

pub static EXTRA: &[&CardDef] = &[&HORROR];
