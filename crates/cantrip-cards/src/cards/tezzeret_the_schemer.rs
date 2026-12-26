use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, effects, pump, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The colorless artifact token named Etherium Cell (CR 111.3, 111.4): the effect names it and gives it no subtype.
pub static ETHERIUM_CELL: CardDef = CardDef {
    name: "Etherium Cell",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[mana_ability(TAP.and(SACRIFICE_THIS), add_any_color(1), "{T}, Sacrifice this token: Add one mana of any color.")],
    text: "{T}, Sacrifice this token: Add one mana of any color.",
    ..CardDef::BLANK
};

fn create_an_etherium_cell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ETHERIUM_CELL, 1)?;
    Ok(())
}

/// "Target creature gets +X/-X until end of turn, where X is the number of artifacts you control" (CR 608.2h): X is fixed as the
/// ability resolves.
fn target_gets_plus_x_minus_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = artifacts_you_control(g, item.controller) as i32;
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    pump(g, item.object, creature, x, -x);
    Ok(())
}

/// −7's emblem (CR 114.1). What it makes of the artifact lasts for as long as the game does (CR 611.2a).
pub static EMBLEM: CardDef = CardDef {
    name: "Tezzeret the Schemer emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        effects::first_target_becomes_artifact_creature_for_good::<5, 5>,
        "At the beginning of combat on your turn, target artifact you control becomes an artifact creature with base power and toughness 5/5.",
    )
    .targets(&[targets::ARTIFACT_YOU_CONTROL])],
    text: "At the beginning of combat on your turn, target artifact you control becomes an artifact creature with base power and toughness 5/5.",
    ..CardDef::BLANK
};

fn get_the_emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            create_an_etherium_cell,
            "+1: Create a colorless artifact token named Etherium Cell with \"{T}, Sacrifice this token: Add one mana of any color.\"",
        ),
        ability(
            loyalty(-2),
            target_gets_plus_x_minus_x,
            "\u{2212}2: Target creature gets +X/-X until end of turn, where X is the number of artifacts you control.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            loyalty(-7),
            get_the_emblem,
            "\u{2212}7: You get an emblem with \"At the beginning of combat on your turn, target artifact you control becomes an artifact creature with base power and toughness 5/5.\"",
        ),
    ],
    ..oracle::TEZZERET_THE_SCHEMER
};

pub static EXTRA: &[&CardDef] = &[&ETHERIUM_CELL, &EMBLEM];
