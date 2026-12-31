use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static OOZE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Ooze)
};

/// "Create a 2/2 green Ooze creature token." (CR 111.1): one `OOZE` under the controller of the resolving ability, the
/// same for the enters trigger and the activated ability.
fn create_a_2_2_green_ooze(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &OOZE, 1)?;
    Ok(())
}

/// "At the beginning of your end step, put a +1/+1 counter on each Ooze you control." (CR 122.1, 608.2c): every permanent
/// Biogenic Ooze's controller controls with the Ooze subtype as the trigger resolves, all of them at once, the source among them.
fn put_a_plus_one_counter_on_each_ooze_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_each_of_subtype_you_control(g, item, Subtype::Ooze, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_a_2_2_green_ooze,
            "When this creature enters, create a 2/2 green Ooze creature token.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            put_a_plus_one_counter_on_each_ooze_you_control,
            "At the beginning of your end step, put a +1/+1 counter on each Ooze you control.",
        ),
        ability(
            Cost::mana(mana("{1}{G}{G}{G}")),
            create_a_2_2_green_ooze,
            "{1}{G}{G}{G}: Create a 2/2 green Ooze creature token.",
        ),
    ],
    ..oracle::BIOGENIC_OOZE
};

pub static EXTRA: &[&CardDef] = &[&OOZE];
