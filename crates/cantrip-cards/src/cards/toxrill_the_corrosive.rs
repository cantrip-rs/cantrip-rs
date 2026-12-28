use cantrip_api::*;
use cantrip_mechanics::{effects, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 black Slug creature token (CR 111.3, 111.4).
pub static SLUG: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Slug)
};

/// "Put a slime counter on each creature you don't control." (CR 122.1, 101.4): every opponent's creature, all at once.
fn a_slime_counter_on_each_creature_you_dont_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .state()
        .opponents(item.controller)
        .flat_map(|p| g.permanents_of(p))
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .collect();
    effects::counters_on_each(g, &creatures, CounterKind::Slime, 1);
    Ok(())
}

/// "Get -1/-1 for each slime counter on them." (CR 613.4c, 122.1): each creature's own slime counters, whoever put them there.
fn minus_one_minus_one_for_each_slime_counter(q: &dyn LayerQuery, _: ObjectId, affected: ObjectId, chars: &mut Chars) {
    let n = q.state().obj(affected).counters(CounterKind::Slime);
    chars.power = chars.power.map(|v| v - n);
    chars.toughness = chars.toughness.map(|v| v - n);
}

fn slug(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Slug))
}

fn create_a_slug(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SLUG, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability_for_each(
        Layer::PtModify,
        statics::your_opponents_creatures,
        minus_one_minus_one_for_each_slime_counter,
        "Creatures you don't control get -1/-1 for each slime counter on them.",
    )],
    abilities: &[
        triggered(
            triggers::EACH_END_STEP,
            a_slime_counter_on_each_creature_you_dont_control,
            "At the beginning of each end step, put a slime counter on each creature you don't control.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_an_opponent_controls_with_counter_dies::<{ CounterKind::Slime as usize }>),
            create_a_slug,
            "Whenever a creature you don't control with a slime counter on it dies, create a 1/1 black Slug creature token.",
        ),
        ability(cost("{U}{B}").and(sacrifice(1, slug)), effects::draw_a_card, "{U}{B}, Sacrifice a Slug: Draw a card."),
    ],
    ..oracle::TOXRILL_THE_CORROSIVE
};

pub static EXTRA: &[&CardDef] = &[&SLUG];
