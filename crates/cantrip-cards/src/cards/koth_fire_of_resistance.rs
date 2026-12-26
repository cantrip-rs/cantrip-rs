use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, lands, library, permanents_with_subtype_you_control, select, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// +2: "Search your library for a basic Mountain card, reveal it, put it into your hand, then shuffle." (CR 701.23)
fn find_a_basic_mountain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::BASIC_MOUNTAIN_CARD, true)?;
    Ok(())
}

/// −3: "Koth deals damage to target creature equal to the number of Mountains you control." (CR 120.3, 608.2h): counted as this
/// resolves, a permanent of any kind that is a Mountain, the word read through Koth's text (CR 612).
fn damage_for_your_mountains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mountain = g.words(item.object).subtype(Subtype::Mountain);
    let n = permanents_with_subtype_you_control(&*g, item.controller, mountain);
    damage_target(g, item, 0, n as u32);
    Ok(())
}

/// −7: "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

/// The emblem is the source of the damage, and is colorless (CR 114.4, 105.2c).
pub static EMBLEM: CardDef = CardDef {
    name: "Koth, Fire of Resistance emblem",
    has_cost: false,
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_enters::<{ lands::sub(Subtype::Mountain) }>),
        effects::damage_first_target::<4>,
        "Whenever a Mountain you control enters, this emblem deals 4 damage to any target.",
    )
    .targets(&[targets::ANY])],
    text: "Whenever a Mountain you control enters, this emblem deals 4 damage to any target.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(2),
            find_a_basic_mountain,
            "+2: Search your library for a basic Mountain card, reveal it, put it into your hand, then shuffle.",
        ),
        ability(
            loyalty(-3),
            damage_for_your_mountains,
            "\u{2212}3: Koth deals damage to target creature equal to the number of Mountains you control.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            loyalty(-7),
            emblem,
            "\u{2212}7: You get an emblem with \"Whenever a Mountain you control enters, this emblem deals 4 damage to any target.\"",
        ),
    ],
    ..oracle::KOTH_FIRE_OF_RESISTANCE
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
