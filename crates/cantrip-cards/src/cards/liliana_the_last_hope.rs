use cantrip_api::*;
use cantrip_mechanics::{effects, library, permanents_with_subtype_you_control, select, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// −2: "Mill two cards, then you may return a creature card from your graveyard to your hand." (CR 701.17, 608.2c): any creature card
/// there after the mill, chosen as this resolves.
fn mill_then_may_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_return_a_card(g, item, 2, select::creature_cards(select::up_to(1)))
}

/// −7: "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

/// "Create X 2/2 black Zombie creature tokens, where X is two plus the number of Zombies you control." (CR 608.2h): every permanent
/// of that type counts as this resolves, not only creatures.
fn create_two_plus_your_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let count = permanents_with_subtype_you_control(&*g, item.controller, zombie) as u32;
    tokens::create(g, item.controller, &tokens::ZOMBIE, 2 + count)?;
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Liliana, the Last Hope emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        create_two_plus_your_zombies,
        "At the beginning of your end step, create X 2/2 black Zombie creature tokens, where X is two plus the number of Zombies you control.",
    )],
    text: "At the beginning of your end step, create X 2/2 black Zombie creature tokens, where X is two plus the number of Zombies you control.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::target_creature_gets_until_your_next_turn::<-2, -1>, "+1: Up to one target creature gets -2/-1 until your next turn.").targets(&[targets::CREATURE.optional()]),
        ability(loyalty(-2), mill_then_may_return, "\u{2212}2: Mill two cards, then you may return a creature card from your graveyard to your hand."),
        ability(
            loyalty(-7),
            emblem,
            "\u{2212}7: You get an emblem with \"At the beginning of your end step, create X 2/2 black Zombie creature tokens, where X is two plus the number of Zombies you control.\"",
        ),
    ],
    ..oracle::LILIANA_THE_LAST_HOPE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE, &EMBLEM];
