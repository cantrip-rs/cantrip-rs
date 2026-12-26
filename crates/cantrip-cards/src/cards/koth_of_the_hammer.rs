use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, effects, lands, permanents_with_subtype_you_control, statics, targets, tokens};
use cantrip_oracle as oracle;

/// +1: "Untap target Mountain. It becomes a 4/4 red Elemental creature until end of turn. It's still a land." (CR 701.26b, 205.1b,
/// 611.2a): any player's Mountain, tapped or not. The color replaces its own, the types are added.
fn untap_and_animate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    g.untap(land);
    g.end_sentence();
    let words = g.words(item.object);
    let elemental = Animation {
        power: 4,
        toughness: 4,
        colors: Some(ColorSet::of(words.color(Color::Red))),
        types: TypeSet::NONE,
        subtypes: &[words.subtype(Subtype::Elemental)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::NONE,
        ability: None,
    };
    animate(g, item.object, land, &elemental, Duration::EndOfTurn);
    Ok(())
}

/// −2: "Add {R} for each Mountain you control." (CR 106.1, 608.2h): counted as this resolves; a loyalty ability is no mana ability
/// (CR 605.1a), so it uses the stack.
fn add_red_for_your_mountains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mountain = g.words(item.object).subtype(Subtype::Mountain);
    let n = permanents_with_subtype_you_control(&*g, item.controller, mountain);
    g.add_mana(item.controller, Mana::R, n as u32);
    Ok(())
}

/// −5: "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

/// The emblem gives each Mountain its controller controls the ability (CR 114.4, 613.1f), the Mountain itself the ability's and the
/// damage's source (CR 113.7).
pub static EMBLEM: CardDef = CardDef {
    name: "Koth of the Hammer emblem",
    has_cost: false,
    delayed: &[ability(TAP, effects::damage_first_target::<1>, "{T}: This land deals 1 damage to any target.").targets(&[targets::ANY])],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Mountain) }>,
        statics::grant_delayed_ability,
        "Mountains you control have '{T}: This land deals 1 damage to any target.'",
    )],
    text: "Mountains you control have '{T}: This land deals 1 damage to any target.'",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            untap_and_animate,
            "+1: Untap target Mountain. It becomes a 4/4 red Elemental creature until end of turn. It's still a land.",
        )
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Mountain) }>)]),
        ability(loyalty(-2), add_red_for_your_mountains, "\u{2212}2: Add {R} for each Mountain you control.").produces_mana(),
        ability(
            loyalty(-5),
            emblem,
            "\u{2212}5: You get an emblem with \"Mountains you control have '{T}: This land deals 1 damage to any target.'\"",
        ),
    ],
    ..oracle::KOTH_OF_THE_HAMMER
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
