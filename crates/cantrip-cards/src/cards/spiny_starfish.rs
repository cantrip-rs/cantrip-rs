use cantrip_api::*;
use cantrip_mechanics::{regenerate, tokens, triggers::EACH_END_STEP};
use cantrip_oracle as oracle;

static STARFISH: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(1),
    ..token!(Starfish)
};

/// "Each time it regenerated this turn" (CR 701.19a): the shields it used, whatever made them, not those made for it; another object if
/// it left and came back (CR 400.7).
fn times_this_regenerated_this_turn(q: &dyn Query, this: ObjectId) -> usize {
    q.history().count(EventQuery::kind(EventMask::REGENERATED).this_turn().object(this))
}

fn this_regenerated_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    times_this_regenerated_this_turn(q, asker.source) > 0
}

/// Counted as the ability resolves (CR 608.2h), so a regeneration in response counts too.
fn a_starfish_for_each_time(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let times = times_this_regenerated_this_turn(g, item.object) as u32;
    tokens::create(g, item.controller, &STARFISH, times)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}"), regenerate::this_effect, "{U}: Regenerate this creature."),
        triggered(
            EACH_END_STEP,
            a_starfish_for_each_time,
            "At the beginning of each end step, if this creature regenerated this turn, create a 0/1 blue Starfish creature token for each time it regenerated this turn.",
        )
        .condition(this_regenerated_this_turn),
    ],
    ..oracle::SPINY_STARFISH
};

pub static EXTRA: &[&CardDef] = &[&STARFISH];
