use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, statics, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Put a loyalty counter on each Garruk you control" (CR 122.1, 205.3j): each permanent with that planeswalker type, on this
/// ability's controller's side as it resolves.
fn loyalty_on_each_garruk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_each_of_subtype_you_control(g, item, Subtype::Garruk, CounterKind::Loyalty, 1);
    Ok(())
}

/// The 2/2 black and green Wolf creature token with "When this token dies, put a loyalty counter on each Garruk you control."
pub static WOLF: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Black).0 | ColorSet::of(Color::Green).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    abilities: &[triggered(triggers::THIS_DIES, loyalty_on_each_garruk, "When this token dies, put a loyalty counter on each Garruk you control.")],
    text: "When this token dies, put a loyalty counter on each Garruk you control.",
    ..token!(Wolf)
};

fn create_two_wolves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WOLF, 2)?;
    Ok(())
}

/// "−3: Destroy target creature. Draw a card." The card is drawn whether or not the creature was destroyed.
fn destroy_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static EMBLEM: CardDef = CardDef {
    name: "Garruk, Cursed Huntsman emblem",
    has_cost: false,
    text: "Creatures you control get +3/+3 and have trample.",
    statics: &[
        static_ability(Layer::Ability, statics::your_creatures, statics::have_trample, "Creatures you control get +3/+3 and have trample."),
        static_ability(Layer::PtModify, statics::your_creatures, statics::plus_pt::<3, 3>, "Creatures you control get +3/+3 and have trample.")
            .continues(),
    ],
    ..CardDef::BLANK
};

/// "−6: You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(0),
            create_two_wolves,
            "0: Create two 2/2 black and green Wolf creature tokens with \"When this token dies, put a loyalty counter on each Garruk you control.\"",
        ),
        ability(loyalty(-3), destroy_and_draw, "\u{2212}3: Destroy target creature. Draw a card.").targets(&[targets::CREATURE]),
        ability(loyalty(-6), emblem, "\u{2212}6: You get an emblem with \"Creatures you control get +3/+3 and have trample.\""),
    ],
    ..oracle::GARRUK_CURSED_HUNTSMAN
};

pub static EXTRA: &[&CardDef] = &[&WOLF, &EMBLEM];
