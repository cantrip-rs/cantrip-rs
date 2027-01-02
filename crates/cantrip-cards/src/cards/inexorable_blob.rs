use cantrip_api::*;
use cantrip_mechanics::{combat, triggers, you_have_delirium};
use cantrip_oracle as oracle;

/// The 3/3 green Ooze creature token of the delirium attack trigger. No other printed card makes it.
static OOZE_3_3: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Ooze)
};

/// "Create a 3/3 green Ooze creature token that's tapped and attacking" (CR 111.1, 508.4): one Ooze, tapped, attacking what its
/// controller chooses for it (asked only when there is a choice).
fn create_tapped_and_attacking_ooze(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let ooze = g.card_id(&OOZE_3_3);
    combat::create_attacking_of_your_choice(g, item.controller, item.object, ooze, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        create_tapped_and_attacking_ooze,
        "Delirium \u{2014} Whenever this creature attacks, if there are four or more card types among cards in your graveyard, create a 3/3 green Ooze creature token that's tapped and attacking.",
    )
    .condition(you_have_delirium)],
    ..oracle::INEXORABLE_BLOB
};

/// The 3/3 green Ooze token the attack trigger makes.
pub static EXTRA: &[&CardDef] = &[&OOZE_3_3];
