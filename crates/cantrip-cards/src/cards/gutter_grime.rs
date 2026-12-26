use cantrip_api::*;
use cantrip_mechanics::statics::power_and_toughness_are_the_counters_on_the_one_that_made_it;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// The green Ooze creature token (CR 111.4), its power and toughness counted on the Gutter Grime that makes it.
pub static OOZE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_the_counters_on_the_one_that_made_it::<{ CounterKind::Slime as usize }>,
        "This token's power and toughness are each equal to the number of slime counters on Gutter Grime.",
    )
    .lost_pt(0, 0)],
    text: "This token's power and toughness are each equal to the number of slime counters on Gutter Grime.",
    ..token!(Ooze)
};

/// "Put a slime counter on this enchantment, then create a green Ooze creature token with "This token's power and toughness are each
/// equal to the number of slime counters on Gutter Grime."" (CR 122.1, 111.1): with this enchantment gone no counter is put, and the
/// Ooze is still made.
fn put_a_slime_counter_then_create_an_ooze(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Slime, 1);
    g.end_sentence();
    let card = g.card_id(&OOZE);
    let values = g.token_copy(card, item.object).unwrap_or(Copiable::of(card)).naming_source(item.object);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONTOKEN_CREATURE_YOU_CONTROL_DIES,
        put_a_slime_counter_then_create_an_ooze,
        "Whenever a nontoken creature you control dies, put a slime counter on this enchantment, then create a green Ooze creature token with \"This token's power and toughness are each equal to the number of slime counters on Gutter Grime.\"",
    )],
    ..oracle::GUTTER_GRIME
};

pub static EXTRA: &[&CardDef] = &[&OOZE];
