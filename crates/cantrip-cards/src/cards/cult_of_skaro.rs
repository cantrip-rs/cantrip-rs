use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Thay - Put a +1/+1 counter on each artifact creature you control" (CR 122.1, 122.1a): every permanent the controller has that
/// is an artifact and a creature gets one, read as the mode resolves. Cult of Skaro is itself an artifact creature and counts.
fn thay_put_a_counter_on_each_artifact_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifact_creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Artifact) && g.chars(id).is(CardType::Creature))
        .collect();
    effects::counters_on_each(g, &artifact_creatures, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Caan - Draw two cards" (CR 121.1): the controller of the trigger draws.
fn caan_draw_two_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

/// "Sec - Create a 3/3 black Dalek artifact creature token with menace" (CR 111.4): made under the controller of the trigger.
fn sec_create_a_menace_dalek(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DALEK, 1).map(|_| ())
}

/// "Jast - Each opponent loses 4 life" (CR 119.3): every opponent still in the game loses it together.
fn jast_each_opponent_loses_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.each_opponent_loses_life(item.controller, 4);
    Ok(())
}

/// "Choose one at random" (CR 603.3c, 700.2b): the game picks the mode as the ability is put on the stack, so players respond
/// knowing it and a copy has the same one (CR 707.10). A `[Dice]` face of 1 to 4 gives Thay, Caan, Sec and Jast in order.
static MODES: ModalDef = modes(&[
    mode(thay_put_a_counter_on_each_artifact_creature, "Thay \u{2014} Put a +1/+1 counter on each artifact creature you control."),
    mode(caan_draw_two_cards, "Caan \u{2014} Draw two cards."),
    mode(sec_create_a_menace_dalek, "Sec \u{2014} Create a 3/3 black Dalek artifact creature token with menace."),
    mode(jast_each_opponent_loses_four, "Jast \u{2014} Each opponent loses 4 life."),
])
.chosen_at_random();

/// A 3/3 black Dalek artifact creature token with menace (CR 111.4).
pub static DALEK: CardDef = CardDef {
    has_cost: false,
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Menace]),
    ..token!(Dalek)
};

pub static EXTRA: &[&CardDef] = &[&DALEK];

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ATTACKS,
        &MODES,
        "Whenever Cult of Skaro attacks, choose one at random \u{2014}\n\u{2022} Thay \u{2014} Put a +1/+1 counter on each artifact creature you control.\n\u{2022} Caan \u{2014} Draw two cards.\n\u{2022} Sec \u{2014} Create a 3/3 black Dalek artifact creature token with menace.\n\u{2022} Jast \u{2014} Each opponent loses 4 life.",
    )],
    ..oracle::CULT_OF_SKARO
};
