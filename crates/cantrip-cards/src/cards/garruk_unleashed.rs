use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, library, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "−2: Create a 3/3 green Beast creature token. Then if an opponent controls more creatures than you, put a loyalty counter on
/// Garruk." (CR 608.2c, 608.2h): the creatures are counted after the Beast is made, each opponent's against yours.
fn beast_then_loyalty(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_a_3_3_beast(g, item)?;
    g.end_sentence();
    let yours = creatures_you_control(g, item.controller);
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    if opponents.into_iter().any(|opponent| creatures_you_control(g, opponent) > yours) {
        effects::put_loyalty_counter_on_this(g, item)?;
    }
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Garruk, Unleashed emblem",
    has_cost: false,
    text: "At the beginning of your end step, you may search your library for a creature card, put it onto the battlefield, then shuffle.",
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        library::may_search_for_a_creature_onto_the_battlefield,
        "At the beginning of your end step, you may search your library for a creature card, put it onto the battlefield, then shuffle.",
    )],
    ..CardDef::BLANK
};

/// "−7: You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            effects::target_creature_gets_and_gains_trample::<3, 3>,
            "+1: Up to one target creature gets +3/+3 and gains trample until end of turn.",
        )
        .targets(&[targets::CREATURE.optional()]),
        ability(
            loyalty(-2),
            beast_then_loyalty,
            "\u{2212}2: Create a 3/3 green Beast creature token. Then if an opponent controls more creatures than you, put a loyalty counter on Garruk.",
        ),
        ability(
            loyalty(-7),
            emblem,
            "\u{2212}7: You get an emblem with \"At the beginning of your end step, you may search your library for a creature card, put it onto the battlefield, then shuffle.\"",
        ),
    ],
    ..oracle::GARRUK_UNLEASHED
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3, &EMBLEM];
