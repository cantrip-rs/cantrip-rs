use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "This token's power and toughness are each equal to the number of slime counters on Gutter Grime." (CR 604.3, 613.4a): on the Gutter
/// Grime that made this token, or the token this is a copy of, and on no other (CR 201.5a), counted as it stands. A merged permanent
/// has this ability from whichever component is the Ooze (CR 702.140e), whose values say the name. Once that one has
/// left the battlefield it has no counters (the 2011-09-22 ruling).
fn power_and_toughness_are_the_slime_counters_on_gutter_grime(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let slime = state
        .obj(source)
        .copy
        .and_then(|values| values.source_named().or_else(|| state.merged_sources(&values).iter().find_map(|below| below.source_named())))
        .filter(|grime| state.battlefield().contains(grime))
        .map_or(0, |grime| state.obj(grime).counters(CounterKind::Slime) as i32);
    chars.power = Some(slime);
    chars.toughness = Some(slime);
}

/// The green Ooze creature token (CR 111.4), its power and toughness counted on the Gutter Grime that makes it.
pub static OOZE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_the_slime_counters_on_gutter_grime,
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
