use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// II: "Create a 1/1 white Bird creature token with flying." (CR 111.1)
fn chapter_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BIRD, 1)?;
    Ok(())
}

/// III: "Put a +1/+1 counter on each of up to two target creatures." (CR 122.1, 601.2c, 608.2b): on every target still legal,
/// put together, as Grind's -1/-1 counters are.
fn chapter_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::you_and_first_target_player_each_draw::<2>, "I \u{2014} You and target opponent each draw two cards.").targets(&[targets::OPPONENT]),
        chapter(2, chapter_two, "II \u{2014} Create a 1/1 white Bird creature token with flying."),
        chapter(3, chapter_three, "III \u{2014} Put a +1/+1 counter on each of up to two target creatures.").targets(&[targets::CREATURE.between(0, 2)]),
    ],
    ..oracle::LOVE_SONG_OF_NIGHT_AND_DAY
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
