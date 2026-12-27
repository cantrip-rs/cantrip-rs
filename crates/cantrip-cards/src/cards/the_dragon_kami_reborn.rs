use cantrip_api::*;
use cantrip_mechanics::{choose, exile_this_then_return_it_transformed, lands, library, select, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "You gain 2 life. Look at the top three cards of your library. Exile one of them face down with a hatching counter on it, then put
/// the rest on the bottom of your library in any order." (CR 406.3, 122.1, 401.4): a shorter library shows what it has (CR 609.3).
/// Whoever looked may go on looking at the card in exile, whatever becomes of this Saga (the 2022-02-18 ruling).
fn gain_two_and_lay_an_egg(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.gain_life(you, 2);
    let looked = top_of_library(g, you, 3);
    g.look_at(you, &looked);
    let chosen = choose::select(g, you, item.object, Purpose::Exile, looked.clone(), select::cards(select::as_many_as_can(1)))?;
    let moved = g.exile_face_down(&chosen, None);
    let exiled = library::still_exiled(g, &moved);
    let counters: Vec<_> = exiled.iter().map(|&card| (card, CounterKind::Hatching, 1)).collect();
    g.add_counters_together(&counters);
    g.look_at(you, &exiled);
    let rest: Vec<ObjectId> = looked.iter().copied().filter(|&card| !chosen.contains(&card)).collect();
    let order = library::ask_library_order(g, you, item.object, &rest, DestinationKind::LibraryBottom)?;
    g.arrange_library(you, &[], &order);
    Ok(())
}

/// "You may cast a creature spell from among cards you own in exile with hatching counters on them without paying its mana cost" (CR
/// 608.2g, 118.9): whichever permanent put the counters there. The cast is part of the resolution, ignoring timing, any X being 0 (CR
/// 107.3b), and the face cast must be a creature spell (CR 709.3a, 716.3a).
fn hatch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let eggs: Vec<ObjectId> =
        g.state().zone(Zone::exile(you)).iter().copied().filter(|&card| g.obj(card).counters(CounterKind::Hatching) > 0).collect();
    let terms = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &eggs, 1, terms, |g, card, way| {
        g.chars_as_cast(card, way.way, you).is(CardType::Creature)
    })
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_dies::<{ lands::sub(Subtype::Dragon) }>),
        hatch,
        "Whenever this creature or a Dragon you control dies, you may cast a creature spell from among cards you own in exile with hatching counters on them without paying its mana cost.",
    )],
    ..oracle::DRAGON_KAMIS_EGG
};

const LAY: &str = "I, II \u{2014} You gain 2 life. Look at the top three cards of your library. Exile one of them face down with a hatching counter on it, then put the rest on the bottom of your library in any order.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, gain_two_and_lay_an_egg, LAY),
        chapter(2, gain_two_and_lay_an_egg, LAY),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::THE_DRAGON_KAMI_REBORN
};
