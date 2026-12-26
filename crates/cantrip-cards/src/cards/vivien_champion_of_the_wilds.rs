use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, statics, targets, top_of_library};
use cantrip_oracle as oracle;

fn target_gains_reach_and_vigilance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let gains = EffectKind::AddKeywords(Keywords::of(&[Keyword::Reach, Keyword::Vigilance]));
    g.add_effect(item.object, creature, gains, Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

/// "Look at the top three cards of your library. Exile one face down and put the rest on the bottom of your library in any order. For as
/// long as it remains exiled, you may cast it if it's a creature spell" (CR 401.4, 406.3, 608.2d): one is exiled though none of
/// them is a creature card (the ruling), and its owner's timing rules stay (`SpellsAllowed::Creature` gives leave alone).
fn exile_one_of_three_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 3);
    g.look_at(you, &looked);
    let chosen = choose::select(g, you, item.object, Purpose::Exile, looked.clone(), select::cards(select::as_many_as_can(1)))?;
    let rest: Vec<ObjectId> = looked.into_iter().filter(|card| !chosen.contains(card)).collect();
    let order = library::ask_library_order(g, you, item.object, &rest, DestinationKind::LibraryBottom)?;
    library::exile_face_down_may_look_and_play(g, &chosen, you, PlayGrant { spells: SpellsAllowed::Creature, ..PlayGrant::CAST });
    g.arrange_library(you, &[], &order);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    flash_rules: &[statics::creature_spells_you_cast],
    abilities: &[
        ability(
            loyalty(1),
            target_gains_reach_and_vigilance,
            "+1: Until your next turn, up to one target creature gains reach and vigilance.",
        )
        .targets(&[targets::CREATURE.optional()]),
        ability(
            loyalty(-2),
            exile_one_of_three_face_down,
            "\u{2212}2: Look at the top three cards of your library. Exile one face down and put the rest on the bottom of your library in any order. For as long as it remains exiled, you may cast it if it's a creature spell.",
        ),
    ],
    ..oracle::VIVIEN_CHAMPION_OF_THE_WILDS
};
