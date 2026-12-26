use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on target creature. It becomes an Angel in addition to its other types and gains flying." (CR 205.1b,
/// 611.2a, 613.1d, 613.1f): no duration, so it is an Angel with flying for as long as it is on the battlefield (the ruling).
fn make_an_angel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 2);
    let angel = g.words(item.object).subtype(Subtype::Angel);
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::AddSubtype(angel), Duration::Indefinite);
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Flying])), Duration::Indefinite);
    });
    Ok(())
}

/// "Return all nonland permanent cards with mana value 3 or less from your graveyard to the battlefield." (CR 110.4a, 202.3): at
/// once.
fn return_them_all(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| targets::is_nonland_permanent_card(&g.chars(card)) && g.mana_value(card) <= 3)
        .map(|card| (card, you))
        .collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), tokens::create_a_soldier_with_lifelink, "+1: Create a 1/1 white Soldier creature token with lifelink."),
        ability(
            loyalty(-2),
            make_an_angel,
            "\u{2212}2: Put two +1/+1 counters on target creature. It becomes an Angel in addition to its other types and gains flying.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            loyalty(-6),
            return_them_all,
            "\u{2212}6: Return all nonland permanent cards with mana value 3 or less from your graveyard to the battlefield.",
        ),
    ],
    ..oracle::ARCHANGEL_ELSPETH
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_LIFELINK];
