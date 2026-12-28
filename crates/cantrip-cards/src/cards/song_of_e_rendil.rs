use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "II — Create a Treasure token and a 2/2 blue Bird creature token with flying." (CR 111.1, 111.4): one instruction, so both enter
/// at once, under the ability's controller.
fn treasure_and_blue_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_one_of_each(g, item, &[&tokens::TREASURE, &tokens::BLUE_BIRD])
}

/// "III — Put a flying counter on each creature you control without flying." (CR 122.1, 702.9) The creatures are those the
/// controller controls without flying as the chapter resolves, and all of them get the counter at once (CR 101.4).
fn flying_counter_on_each_creature_without_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !g.chars(id).has(Keyword::Flying))
        .collect();
    effects::counters_on_each(g, &creatures, CounterKind::Flying, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::scry_then_draw_two::<2>, "I — Scry 2, then draw two cards."),
        chapter(
            2,
            treasure_and_blue_bird,
            "II — Create a Treasure token and a 2/2 blue Bird creature token with flying.",
        ),
        chapter(
            3,
            flying_counter_on_each_creature_without_flying,
            "III — Put a flying counter on each creature you control without flying.",
        ),
    ],
    ..oracle::SONG_OF_E_RENDIL
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE, &tokens::BLUE_BIRD];
