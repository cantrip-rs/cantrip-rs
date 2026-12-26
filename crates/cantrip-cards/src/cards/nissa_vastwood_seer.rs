use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, effects, exile_and_return_transformed, lands_you_control, library, select, targets, tokens, triggers};
use cantrip_oracle as oracle;

const SEARCH: Question = Question::new("SearchLibrary", "search your library for a basic Forest card?", "Reveal it and put it into your hand, then shuffle", "Search", "Don't search");

/// "When Nissa enters, you may search your library for a basic Forest card, reveal it, put it into your hand, then shuffle." (CR
/// 701.23)
fn may_find_a_basic_forest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &SEARCH)? {
        library::find_to_hand(g, item.controller, item.object, select::BASIC_FOREST_CARD, true)?;
    }
    Ok(())
}

/// "If you control seven or more lands" (CR 603.4): asked as the land enters and again as the ability resolves.
fn seven_lands(q: &dyn Query, asker: &Asker) -> bool {
    lands_you_control(q, asker.controller) >= 7
}

/// "Exile Nissa, then return her to the battlefield transformed under her owner's control" (CR 712.11a): nothing if she has left the
/// battlefield already (CR 400.7).
fn transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let owner = g.obj(item.object).owner;
    exile_and_return_transformed(g, item.object, owner)
}

// --- Nissa, Sage Animist -------------------------------------------------------------------------------------------

/// Ashaya, the Awoken World, a legendary 4/4 green Elemental creature token (CR 111.4).
pub static ASHAYA: CardDef = CardDef {
    name: "Ashaya, the Awoken World",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Elemental]),
    power: Some(4),
    toughness: Some(4),
    ..CardDef::BLANK
};

fn minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ASHAYA, 1)?;
    Ok(())
}

/// "−7: Untap up to six target lands. They become 6/6 Elemental creatures. They're still lands." (CR 701.26b, 613.1d, 613.4b): for as
/// long as they are on the battlefield (CR 611.2a).
fn minus_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = targets::legal_objects(g, item);
    effects::untap_targets(g, item)?;
    g.end_sentence();
    let animation = Animation {
        power: 6,
        toughness: 6,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Elemental)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::NONE,
        ability: None,
    };
    g.one_instruction(&mut |g| {
        for &land in &lands {
            animate(g, item.object, land, &animation, Duration::Indefinite);
        }
        Ok(())
    })
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            library::reveal_top_land_onto_battlefield_else_hand,
            "+1: Reveal the top card of your library. If it's a land card, put it onto the battlefield. Otherwise, put it into your hand.",
        ),
        ability(loyalty(-2), minus_two, "\u{2212}2: Create Ashaya, the Awoken World, a legendary 4/4 green Elemental creature token."),
        ability(loyalty(-7), minus_seven, "\u{2212}7: Untap up to six target lands. They become 6/6 Elemental creatures. They're still lands.")
            .targets(&[targets::LAND.between(0, 6)]),
    ],
    ..oracle::NISSA_SAGE_ANIMIST
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_find_a_basic_forest,
            "When Nissa enters, you may search your library for a basic Forest card, reveal it, put it into your hand, then shuffle.",
        ),
        triggered(
            triggers::LANDFALL,
            transform,
            "Whenever a land you control enters, if you control seven or more lands, exile Nissa, then return her to the battlefield transformed under her owner's control.",
        )
        .condition(seven_lands),
    ],
    back: Some(&BACK),
    ..oracle::NISSA_VASTWOOD_SEER
};

pub static EXTRA: &[&CardDef] = &[&ASHAYA];
