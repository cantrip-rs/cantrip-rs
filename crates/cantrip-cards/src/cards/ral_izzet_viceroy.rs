use cantrip_api::*;
use cantrip_mechanics::{damage_target, library, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "+1: Look at the top two cards of your library. Put one of them into your hand and the other into your graveyard." (CR 701.20e)
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_take_one_rest_to_graveyard(g, item.controller, item.object, 2)
}

/// "−3: Ral deals damage to target creature equal to the total number of instant and sorcery cards you own in exile and in your
/// graveyard." (CR 608.2h)
fn minus_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = library::instants_and_sorceries_owned_in_exile_and_graveyard(g, item.controller) as u32;
    damage_target(g, item, 0, n);
    Ok(())
}

/// "This emblem deals 4 damage to any target and you draw two cards": the source is the emblem, which has no color (CR 105.2c, 114.3).
fn four_damage_and_draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 4);
    g.draw(item.controller, 2);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Ral, Izzet Viceroy emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        four_damage_and_draw_two,
        "Whenever you cast an instant or sorcery spell, this emblem deals 4 damage to any target and you draw two cards.",
    )
    .targets(&[targets::ANY])],
    text: "Whenever you cast an instant or sorcery spell, this emblem deals 4 damage to any target and you draw two cards.",
    ..CardDef::BLANK
};

fn minus_eight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), plus_one, "+1: Look at the top two cards of your library. Put one of them into your hand and the other into your graveyard."),
        ability(
            loyalty(-3),
            minus_three,
            "\u{2212}3: Ral deals damage to target creature equal to the total number of instant and sorcery cards you own in exile and in your graveyard.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            loyalty(-8),
            minus_eight,
            "\u{2212}8: You get an emblem with \"Whenever you cast an instant or sorcery spell, this emblem deals 4 damage to any target and you draw two cards.\"",
        ),
    ],
    ..oracle::RAL_IZZET_VICEROY
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
